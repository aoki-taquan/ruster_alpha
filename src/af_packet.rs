use std::io::{Error, ErrorKind, Read, Result, Write};
use std::mem;
use std::os::unix::io::{AsRawFd, RawFd};
use std::pin::Pin;
use std::task::{Context, Poll};

use futures::ready;
use libc::{
    AF_PACKET, CMSG_DATA, CMSG_FIRSTHDR, CMSG_NXTHDR, ETH_P_ALL, PACKET_AUXDATA, SO_BINDTODEVICE,
    SOCK_RAW, SOL_PACKET, SOL_SOCKET, bind, c_int, c_void, close, dup, iovec, msghdr, recvmsg,
    send, setsockopt, sockaddr, sockaddr_ll, socket, socklen_t,
};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

// tpacket_auxdata structure from linux/if_packet.h
#[repr(C)]
#[derive(Debug, Copy, Clone)]
struct TpacketAuxdata {
    tp_status: u32,
    tp_len: u32,
    tp_snaplen: u32,
    tp_mac: u16,
    tp_net: u16,
    tp_vlan_tci: u16,
    tp_vlan_tpid: u16,
}

/// AF_PACKET socket wrapper for raw ethernet frame I/O
pub struct AfPacketSocket {
    fd: RawFd,
    interface_index: u32,
}

impl AfPacketSocket {
    /// Create a new AF_PACKET socket
    pub fn new() -> Result<Self> {
        let fd = unsafe { socket(AF_PACKET, SOCK_RAW, (ETH_P_ALL as u16).to_be() as c_int) };

        if fd < 0 {
            return Err(Error::last_os_error());
        }

        Ok(AfPacketSocket {
            fd,
            interface_index: 0,
        })
    }

    /// Create a new AF_PACKET socket bound to a specific interface
    pub fn new_with_interface(interface_name: &str) -> Result<Self> {
        let mut socket = Self::new()?;
        socket.bind_to_interface(interface_name)?;
        Ok(socket)
    }

    /// Bind the socket to a specific network interface
    pub fn bind_to_interface(&mut self, interface_name: &str) -> Result<()> {
        // Set SO_BINDTODEVICE to bind to specific interface
        let interface_name_cstr = std::ffi::CString::new(interface_name)
            .map_err(|_| Error::new(ErrorKind::InvalidInput, "Invalid interface name"))?;

        let result = unsafe {
            setsockopt(
                self.fd,
                SOL_SOCKET,
                SO_BINDTODEVICE,
                interface_name_cstr.as_ptr() as *const c_void,
                interface_name_cstr.as_bytes().len() as socklen_t,
            )
        };

        if result < 0 {
            return Err(Error::last_os_error());
        }

        // Enable PACKET_AUXDATA to receive VLAN information
        let val: c_int = 1;
        let result = unsafe {
            setsockopt(
                self.fd,
                SOL_PACKET,
                PACKET_AUXDATA,
                &val as *const c_int as *const c_void,
                mem::size_of::<c_int>() as socklen_t,
            )
        };

        if result < 0 {
            return Err(Error::last_os_error());
        }

        // Get interface index
        self.interface_index = self.get_interface_index(interface_name)?;

        // Bind to the interface
        let mut addr: sockaddr_ll = unsafe { mem::zeroed() };
        addr.sll_family = AF_PACKET as u16;
        addr.sll_protocol = (ETH_P_ALL as u16).to_be();
        addr.sll_ifindex = self.interface_index as c_int;

        let result = unsafe {
            bind(
                self.fd,
                &addr as *const sockaddr_ll as *const sockaddr,
                mem::size_of::<sockaddr_ll>() as socklen_t,
            )
        };

        if result < 0 {
            return Err(Error::last_os_error());
        }

        Ok(())
    }

    /// Get interface index by name using ioctl
    fn get_interface_index(&self, interface_name: &str) -> Result<u32> {
        use libc::{SIOCGIFINDEX, ifreq, ioctl};
        use std::ffi::CString;

        let interface_name_cstr = CString::new(interface_name)
            .map_err(|_| Error::new(ErrorKind::InvalidInput, "Invalid interface name"))?;

        let mut ifr: ifreq = unsafe { mem::zeroed() };
        let name_bytes = interface_name_cstr.as_bytes();

        if name_bytes.len() >= ifr.ifr_name.len() {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                "Interface name too long",
            ));
        }

        // Copy interface name to ifr_name
        for (i, &byte) in name_bytes.iter().enumerate() {
            ifr.ifr_name[i] = byte as i8;
        }

        let result = unsafe { ioctl(self.fd, SIOCGIFINDEX, &mut ifr) };

        if result < 0 {
            return Err(Error::last_os_error());
        }

        Ok(unsafe { ifr.ifr_ifru.ifru_ifindex } as u32)
    }

    /// Get the raw file descriptor
    pub fn as_raw_fd(&self) -> RawFd {
        self.fd
    }

    /// Get the interface index
    pub fn interface_index(&self) -> u32 {
        self.interface_index
    }

    /// Set socket to non-blocking mode
    pub fn set_nonblocking(&mut self, nonblocking: bool) -> Result<()> {
        use libc::{F_GETFL, F_SETFL, O_NONBLOCK, fcntl};

        let flags = unsafe { fcntl(self.fd, F_GETFL, 0) };
        if flags < 0 {
            return Err(Error::last_os_error());
        }

        let new_flags = if nonblocking {
            flags | O_NONBLOCK
        } else {
            flags & !O_NONBLOCK
        };

        let result = unsafe { fcntl(self.fd, F_SETFL, new_flags) };
        if result < 0 {
            return Err(Error::last_os_error());
        }

        Ok(())
    }

    /// Parse auxiliary data from recvmsg to extract VLAN information
    fn parse_vlan_auxdata(msg: &msghdr) -> Option<(u16, u16)> {
        let mut cmsg = unsafe { CMSG_FIRSTHDR(msg) };
        while !cmsg.is_null() {
            let cmsg_ref = unsafe { &*cmsg };
            if cmsg_ref.cmsg_level == SOL_PACKET && cmsg_ref.cmsg_type == PACKET_AUXDATA {
                let auxdata = unsafe { &*(CMSG_DATA(cmsg) as *const TpacketAuxdata) };

                // Check if VLAN tag is present (TP_STATUS_VLAN_VALID = 0x10)
                const TP_STATUS_VLAN_VALID: u32 = 0x10;
                if (auxdata.tp_status & TP_STATUS_VLAN_VALID) != 0 {
                    return Some((auxdata.tp_vlan_tci, auxdata.tp_vlan_tpid));
                }
                break;
            }
            cmsg = unsafe { CMSG_NXTHDR(msg, cmsg) };
        }
        None
    }

    /// Reconstruct ethernet frame with VLAN tag
    fn reconstruct_vlan_frame(
        buffer: &mut [u8],
        temp_buffer: &[u8],
        received_len: usize,
        vlan_tci: u16,
        vlan_tpid: u16,
    ) -> Result<usize> {
        // Ethernet frame: dst_mac(6) + src_mac(6) + [TPID(2) + TCI(2)] + ethertype(2) + payload

        if received_len < 12 || buffer.len() < received_len + 4 {
            // Not enough space or invalid packet
            buffer[..received_len].copy_from_slice(&temp_buffer[..received_len]);
            return Ok(received_len);
        }

        // Copy dst_mac and src_mac (first 12 bytes)
        buffer[0..12].copy_from_slice(&temp_buffer[0..12]);

        // Insert VLAN tag (TPID + TCI)
        buffer[12..14].copy_from_slice(&vlan_tpid.to_be_bytes());
        buffer[14..16].copy_from_slice(&vlan_tci.to_be_bytes());

        // Copy the rest (ethertype + payload)
        buffer[16..16 + received_len - 12].copy_from_slice(&temp_buffer[12..received_len]);

        Ok(received_len + 4)
    }

    /// Receive a raw ethernet frame with VLAN tag reconstruction
    ///
    /// This method uses `recvmsg` with `PACKET_AUXDATA` to capture VLAN tag information
    /// that may have been stripped by the kernel. If a VLAN tag is present in the
    /// auxiliary data, it reconstructs the full ethernet frame with the VLAN tag inserted.
    ///
    /// The reconstructed frame format is:
    /// - dst_mac(6) + src_mac(6) + TPID(2) + TCI(2) + ethertype(2) + payload
    ///
    /// # Arguments
    /// * `buffer` - Buffer to store the received frame (must be large enough for VLAN tag)
    ///
    /// # Returns
    /// * `Ok(usize)` - Number of bytes received (including inserted VLAN tag if present)
    /// * `Err(Error)` - I/O error
    pub fn recv_frame(&mut self, buffer: &mut [u8]) -> Result<usize> {
        // Prepare a temporary buffer for receiving the packet without VLAN tag
        let mut temp_buffer = vec![0u8; buffer.len()];

        // Prepare control message buffer for auxiliary data
        let mut control_buffer = vec![0u8; 1024];

        // Setup iovec for the packet data
        let mut iov = iovec {
            iov_base: temp_buffer.as_mut_ptr() as *mut c_void,
            iov_len: temp_buffer.len(),
        };

        // Setup msghdr for recvmsg
        let mut msg: msghdr = unsafe { mem::zeroed() };
        msg.msg_iov = &mut iov as *mut iovec;
        msg.msg_iovlen = 1;
        msg.msg_control = control_buffer.as_mut_ptr() as *mut c_void;
        msg.msg_controllen = control_buffer.len();

        // Receive the packet with auxiliary data
        let result = unsafe { recvmsg(self.fd, &mut msg, 0) };

        if result < 0 {
            return Err(Error::last_os_error());
        }

        let received_len = result as usize;

        // Check for VLAN information in auxiliary data
        if let Some((vlan_tci, vlan_tpid)) = Self::parse_vlan_auxdata(&msg) {
            // VLAN tag was stripped by kernel, reconstruct it
            Self::reconstruct_vlan_frame(buffer, &temp_buffer, received_len, vlan_tci, vlan_tpid)
        } else {
            // No VLAN tag, just copy the received data
            buffer[..received_len].copy_from_slice(&temp_buffer[..received_len]);
            Ok(received_len)
        }
    }

    /// Send a raw ethernet frame
    pub fn send_frame(&mut self, buffer: &[u8]) -> Result<usize> {
        let result = unsafe { send(self.fd, buffer.as_ptr() as *const c_void, buffer.len(), 0) };

        if result < 0 {
            Err(Error::last_os_error())
        } else {
            Ok(result as usize)
        }
    }

    /// Check if socket is ready for reading (non-blocking)
    fn poll_read_ready(&self, cx: &mut Context<'_>) -> Poll<Result<()>> {
        // For simplicity, we'll always return Ready and let the actual read handle EAGAIN/EWOULDBLOCK
        // In a more sophisticated implementation, you'd use epoll or integrate with tokio's reactor
        let _ = cx; // Mark as used to avoid warnings
        Poll::Ready(Ok(()))
    }

    /// Check if socket is ready for writing (non-blocking)
    fn poll_write_ready(&self, cx: &mut Context<'_>) -> Poll<Result<()>> {
        // For simplicity, we'll always return Ready and let the actual write handle EAGAIN/EWOULDBLOCK
        // In a more sophisticated implementation, you'd use epoll or integrate with tokio's reactor
        let _ = cx; // Mark as used to avoid warnings
        Poll::Ready(Ok(()))
    }
}

impl AsRawFd for AfPacketSocket {
    fn as_raw_fd(&self) -> RawFd {
        self.fd
    }
}

// 将来的にはMCSC等で共有できるようにしたい
impl Clone for AfPacketSocket {
    fn clone(&self) -> Self {
        // Duplicate the file descriptor
        let new_fd = unsafe { dup(self.fd) };
        if new_fd < 0 {
            panic!("Failed to duplicate file descriptor");
        }
        AfPacketSocket {
            fd: new_fd,
            interface_index: self.interface_index,
        }
    }
}

impl Drop for AfPacketSocket {
    fn drop(&mut self) {
        unsafe {
            close(self.fd);
        }
    }
}

// Implement std::io::Read trait
impl Read for AfPacketSocket {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        self.recv_frame(buf)
    }
}

// Implement std::io::Write trait
impl Write for AfPacketSocket {
    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        self.send_frame(buf)
    }

    fn flush(&mut self) -> Result<()> {
        // AF_PACKET sockets don't have buffering, so flush is a no-op
        Ok(())
    }
}

// Implement tokio::io::AsyncRead trait
impl AsyncRead for AfPacketSocket {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<Result<()>> {
        let this = self.get_mut();

        // Check if socket is ready for reading
        ready!(this.poll_read_ready(cx))?;

        // Get a temporary buffer for reading
        let temp_buf = &mut vec![0u8; buf.remaining()];

        match this.recv_frame(temp_buf) {
            Ok(n) => {
                if n > 0 {
                    buf.put_slice(&temp_buf[..n]);
                }
                Poll::Ready(Ok(()))
            }
            Err(ref e) if e.kind() == ErrorKind::WouldBlock => {
                cx.waker().wake_by_ref();
                Poll::Pending
            }
            Err(e) => Poll::Ready(Err(e)),
        }
    }
}

// Implement tokio::io::AsyncWrite trait
impl AsyncWrite for AfPacketSocket {
    fn poll_write(self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &[u8]) -> Poll<Result<usize>> {
        let this = self.get_mut();

        // Check if socket is ready for writing
        ready!(this.poll_write_ready(cx))?;

        // Try to write data
        match this.send_frame(buf) {
            Ok(n) => Poll::Ready(Ok(n)),
            Err(ref e) if e.kind() == ErrorKind::WouldBlock => {
                cx.waker().wake_by_ref();
                Poll::Pending
            }
            Err(e) => Poll::Ready(Err(e)),
        }
    }

    fn poll_flush(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Result<()>> {
        // AF_PACKET sockets don't have buffering, so flush is always ready
        Poll::Ready(Ok(()))
    }

    fn poll_shutdown(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Result<()>> {
        // For AF_PACKET sockets, shutdown is essentially closing the socket
        // But we don't want to close it here since Drop will handle it
        Poll::Ready(Ok(()))
    }
}

// Tokio-compatible wrapper that sets non-blocking mode
#[derive(Clone)]
pub struct AsyncAfPacketSocket {
    inner: AfPacketSocket,
}

impl AsyncAfPacketSocket {
    /// Create a new async AF_PACKET socket
    pub fn new() -> Result<Self> {
        let mut socket = AfPacketSocket::new()?;
        socket.set_nonblocking(true)?;
        Ok(AsyncAfPacketSocket { inner: socket })
    }

    /// Create a new async AF_PACKET socket bound to a specific interface
    pub fn new_with_interface(interface_name: &str) -> Result<Self> {
        let mut socket = AfPacketSocket::new_with_interface(interface_name)?;
        socket.set_nonblocking(true)?;
        Ok(AsyncAfPacketSocket { inner: socket })
    }

    /// Get the interface index
    pub fn interface_index(&self) -> u32 {
        self.inner.interface_index()
    }
}

impl AsRawFd for AsyncAfPacketSocket {
    fn as_raw_fd(&self) -> RawFd {
        self.inner.as_raw_fd()
    }
}

impl AsyncRead for AsyncAfPacketSocket {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<Result<()>> {
        Pin::new(&mut self.inner).poll_read(cx, buf)
    }
}

impl AsyncWrite for AsyncAfPacketSocket {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<Result<usize>> {
        Pin::new(&mut self.inner).poll_write(cx, buf)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<()>> {
        Pin::new(&mut self.inner).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<()>> {
        Pin::new(&mut self.inner).poll_shutdown(cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_af_packet_socket_creation() {
        let socket = AfPacketSocket::new();
        assert!(socket.is_ok());
    }

    #[test]
    fn test_sync_read_write() {
        // This test requires root privileges and a network interface
        // Skipping for now, but shows how to use the sync interface
        let _socket = AfPacketSocket::new();
        // let mut buffer = vec![0u8; 1500];
        // let _ = socket.read(&mut buffer);
        // let _ = socket.write(&[0u8; 64]);
    }

    #[tokio::test]
    async fn test_async_read_write() {
        // This test requires root privileges and a network interface
        // Skipping for now, but shows how to use the async interface
        let _socket = AsyncAfPacketSocket::new();
        // let mut buffer = vec![0u8; 1500];
        // let _ = socket.read(&mut buffer).await;
        // let _ = socket.write(&[0u8; 64]).await;
    }
}
