use std::io::{Error, ErrorKind, Read, Result, Write};
use std::mem;
use std::os::unix::io::{AsRawFd, RawFd};
use std::pin::Pin;
use std::task::{Context, Poll};

use futures::ready;
use libc::{
    AF_PACKET, ETH_P_ALL, SO_BINDTODEVICE, SOCK_RAW, SOL_SOCKET, bind, c_int, c_void, close, dup,
    recv, send, setsockopt, sockaddr, sockaddr_ll, socket, socklen_t,
};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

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

    /// Receive a raw ethernet frame
    pub fn recv_frame(&mut self, buffer: &mut [u8]) -> Result<usize> {
        let result = unsafe { recv(self.fd, buffer.as_mut_ptr() as *mut c_void, buffer.len(), 0) };

        if result < 0 {
            Err(Error::last_os_error())
        } else {
            Ok(result as usize)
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
