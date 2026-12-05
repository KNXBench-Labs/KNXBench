//! Pins hand-built A_MemoryExtended_* vectors (AL §3.4.9, Figures 66-71) through decode and encode.

use super::*;

/// A numbered-data `L_Data.ind` whose TPCI octet carries APCI bits 9-8 = `01`.
fn frame(apci_low: u8, payload: &[u8]) -> Vec<u8> {
    let mut bytes = vec![
        0x29,
        0,
        0xbc,
        0x60,
        0x11,
        0x43,
        0x11,
        0xfe,
        (payload.len() + 1) as u8,
        0x41,
        apci_low,
    ];
    bytes.extend_from_slice(payload);
    bytes
}

fn roundtrip(bytes: &[u8], expected: ApplicationService) {
    let decoded = decode_l_data(bytes).unwrap();
    assert_eq!(decoded.service, expected);
    assert_eq!(encode_l_data(&decoded).unwrap(), bytes);
}

#[test]
fn the_four_apcis_are_the_table_bit_patterns() {
    assert_eq!(APCI_MEMORY_EXTENDED_WRITE, 0b01_1111_1011);
    assert_eq!(APCI_MEMORY_EXTENDED_WRITE_RESPONSE, 0b01_1111_1100);
    assert_eq!(APCI_MEMORY_EXTENDED_READ, 0b01_1111_1101);
    assert_eq!(APCI_MEMORY_EXTENDED_READ_RESPONSE, 0b01_1111_1110);
}

#[test]
fn read_and_write_requests_carry_count_then_24_bit_address() {
    roundtrip(
        &frame(0xfd, &[0x03, 0x12, 0x34, 0x56]),
        ApplicationService::MemoryExtendedRead {
            number: 3,
            address: 0x12_3456,
        },
    );
    roundtrip(
        &frame(0xfb, &[0x02, 0x01, 0x00, 0x40, 0xaa, 0x55]),
        ApplicationService::MemoryExtendedWrite {
            address: 0x01_0040,
            data: vec![0xaa, 0x55],
        },
    );
}

#[test]
fn responses_carry_return_code_address_and_optional_data() {
    roundtrip(
        &frame(0xfe, &[0x00, 0xff, 0xff, 0xfe, 0x11, 0x22]),
        ApplicationService::MemoryExtendedReadResponse {
            return_code: 0x00,
            address: 0xff_fffe,
            data: vec![0x11, 0x22],
        },
    );
    // Figure 68: an error Return Code ends the APDU with the address.
    roundtrip(
        &frame(0xfe, &[0xfd, 0x00, 0x00, 0x10]),
        ApplicationService::MemoryExtendedReadResponse {
            return_code: MEMORY_EXTENDED_ADDRESS_VOID,
            address: 0x10,
            data: vec![],
        },
    );
    roundtrip(
        &frame(0xfc, &[0x00, 0x00, 0x40, 0x00]),
        ApplicationService::MemoryExtendedWriteResponse {
            return_code: MEMORY_EXTENDED_SUCCESS,
            address: 0x4000,
            confirmation: vec![],
        },
    );
    // Figure 71: Return Code 01h is followed by a two-octet CRC.
    roundtrip(
        &frame(0xfc, &[0x01, 0x00, 0x40, 0x00, 0xbe, 0xef]),
        ApplicationService::MemoryExtendedWriteResponse {
            return_code: 0x01,
            address: 0x4000,
            confirmation: vec![0xbe, 0xef],
        },
    );
}

#[test]
fn a_zero_count_read_decodes_so_the_device_can_refuse_it() {
    let decoded = decode_l_data(&frame(0xfd, &[0x00, 0x00, 0x00, 0x00])).unwrap();
    assert_eq!(
        decoded.service,
        ApplicationService::MemoryExtendedRead {
            number: 0,
            address: 0,
        }
    );
}

#[test]
fn malformed_shapes_stay_raw_as_other() {
    // A write whose count disagrees with its data, and a read with a tail.
    for (low, payload) in [
        (0xfb, &[0x03, 0x00, 0x00, 0x00, 0x01][..]),
        (0xfd, &[0x01, 0x00, 0x00, 0x00, 0x01][..]),
        (0xfe, &[0x00, 0x00, 0x00][..]),
    ] {
        let bytes = frame(low, payload);
        let decoded = decode_l_data(&bytes).unwrap();
        assert_eq!(
            decoded.service,
            ApplicationService::Other {
                apci: 0x100 | u16::from(low),
                data: payload.to_vec(),
            }
        );
        assert_eq!(encode_l_data(&decoded).unwrap(), bytes);
    }
}

#[test]
fn encode_refuses_what_the_fields_cannot_hold() {
    let mut decoded = decode_l_data(&frame(0xfd, &[0x01, 0x00, 0x00, 0x00])).unwrap();
    decoded.service = ApplicationService::MemoryExtendedRead {
        number: 0,
        address: 0,
    };
    assert!(matches!(
        encode_l_data(&decoded),
        Err(CemiError::MemoryOctetCountOutOfRange {
            number: 0,
            max: 250
        })
    ));
    decoded.service = ApplicationService::MemoryExtendedWrite {
        address: 0,
        data: vec![0; 251],
    };
    assert!(matches!(
        encode_l_data(&decoded),
        Err(CemiError::MemoryOctetCountOutOfRange {
            number: 251,
            max: 250
        })
    ));
    decoded.service = ApplicationService::MemoryExtendedWrite {
        address: MEMORY_EXTENDED_ADDRESS_LIMIT,
        data: vec![1],
    };
    assert_eq!(
        encode_l_data(&decoded),
        Err(CemiError::MemoryExtendedAddressOutOfRange(
            MEMORY_EXTENDED_ADDRESS_LIMIT
        ))
    );
}
