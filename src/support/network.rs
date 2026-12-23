use std::net::{IpAddr, Ipv6Addr};

const IPV6_NETWORK: u128 = u128::MAX << 64;

/// The address that limits count visitors by: an IPv4 address as it is, or the `/64` network of an IPv6 one, since a
/// single connection gets that whole network. Like `Request::ip_network`, for actions that only have the address.
pub fn network(ip: IpAddr) -> IpAddr {
    match ip.to_canonical() {
        IpAddr::V6(address) => Ipv6Addr::from_bits(address.to_bits() & IPV6_NETWORK).into(),
        address => address,
    }
}
