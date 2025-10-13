# Configuration
概念図

```mermaid
classDiagram
    class Config {
        +interfaces: HashMap~String, InterfaceType~
    }

    class InterfaceType{
        <<enumeration>>
        Physical(PhysicalInterface)
        Vlan(RouteportConfig)
    }

    class PhysicalInterface {
        +String description
        +SwitchportState state
    }
    class SwitchportState {
        <<enumeration>>
        Switchport(SwitchportConfig)
        Routed(RouteportConfig)
    }

    class SwitchportConfig {
        +u16 native_vlan
        +Vec~u16~ allowed_vlans
    }

    class RouteportConfig {
        +Option~IpAddr~ ip_address
        ...
    }

    Config "1" *-- "many" InterfaceType : has
    InterfaceType "1"..>"1" PhysicalInterface : is a
    InterfaceType "1"..>"1" RouteportConfig : is a
    PhysicalInterface "1" *-- "1" SwitchportState : has
    SwitchportState "1"..>"1" SwitchportConfig : is a
    SwitchportState "1"..>"1" RouteportConfig : is a

```