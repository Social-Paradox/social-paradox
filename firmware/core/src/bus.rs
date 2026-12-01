pub fn describe_addresses(addresses: &[u8]) -> String {
    if addresses.is_empty() {
        return "no devices".to_owned();
    }
    addresses
        .iter()
        .map(|address| format!("{address:#04x}"))
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_bus_is_described_explicitly() {
        assert_eq!(describe_addresses(&[]), "no devices");
    }

    #[test]
    fn addresses_are_zero_padded_hex_in_scan_order() {
        assert_eq!(describe_addresses(&[0x08, 0x62]), "0x08, 0x62");
    }
}
