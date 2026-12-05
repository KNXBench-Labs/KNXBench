//! Pins the simulator's A_MemoryExtended_Read/Write answers: storage, fill and Return Codes.

use super::*;

/// Sends one connectionless request and returns the first application answer.
async fn ask(device: &SimulatedDevice, service: ApplicationService) -> ApplicationService {
    let mut events = device.subscribe();
    device
        .send_frame(
            Destination::Individual(device.address()),
            Tpci::UnnumberedData,
            service,
        )
        .await
        .unwrap();
    loop {
        match events.try_recv().expect("the device answers at once") {
            TunnelEvent::Telegram(frame)
                if frame.service != ApplicationService::NoApplicationPdu =>
            {
                assert_eq!(frame.transport, Tpci::UnnumberedData);
                return frame.service;
            }
            _ => continue,
        }
    }
}

fn device(configure: impl FnOnce(&mut SimulatorConfig)) -> SimulatedDevice {
    let mut config = SimulatorConfig {
        max_apdu_length: Some(254),
        ..SimulatorConfig::default()
    };
    configure(&mut config);
    SimulatedDevice::with_config(config)
}

fn read(number: u8, address: u32) -> ApplicationService {
    ApplicationService::MemoryExtendedRead { number, address }
}

fn write(address: u32, data: &[u8]) -> ApplicationService {
    ApplicationService::MemoryExtendedWrite {
        address,
        data: data.to_vec(),
    }
}

fn write_answer(return_code: u8, address: u32) -> ApplicationService {
    ApplicationService::MemoryExtendedWriteResponse {
        return_code,
        address,
        confirmation: vec![],
    }
}

fn read_answer(return_code: u8, address: u32, data: &[u8]) -> ApplicationService {
    ApplicationService::MemoryExtendedReadResponse {
        return_code,
        address,
        data: data.to_vec(),
    }
}

#[tokio::test]
async fn a_write_is_stored_and_read_back_at_a_24_bit_address() {
    let device = device(|_| {});
    let data: Vec<u8> = (0..250).map(|i| i as u8).collect();
    assert_eq!(
        ask(&device, write(0x12_3400, &data)).await,
        write_answer(MEMORY_EXTENDED_SUCCESS, 0x12_3400)
    );
    assert_eq!(
        ask(&device, read(250, 0x12_3400)).await,
        read_answer(MEMORY_EXTENDED_SUCCESS, 0x12_3400, &data)
    );
    assert_eq!(device.memory(0x12_3400, 2), vec![Some(0), Some(1)]);
    assert!(device.memory_was_written());
    assert_eq!(
        device.seen(),
        vec![
            Seen::MemoryExtendedWrite {
                address: 0x12_3400,
                data,
            },
            Seen::MemoryExtendedRead {
                address: 0x12_3400,
                number: 250,
            },
        ]
    );
}

#[tokio::test]
async fn the_write_answer_does_not_wait_for_verify_mode() {
    // §3.4.9.2: "The setting of the Verify Mode has no influence on this service".
    let device = device(|config| config.verify_mode_supported = false);
    assert_eq!(
        ask(&device, write(0x40, &[0xAB])).await,
        write_answer(MEMORY_EXTENDED_SUCCESS, 0x40)
    );
}

#[tokio::test]
async fn unwritten_memory_reads_as_the_fill_byte() {
    let zero = device(|_| {});
    assert_eq!(
        ask(&zero, read(3, 0xFF_FFFD)).await,
        read_answer(MEMORY_EXTENDED_SUCCESS, 0xFF_FFFD, &[0, 0, 0])
    );
    let erased = device(|config| config.memory_fill = 0xFF);
    erased.preset_memory(0x101, &[0x5A]);
    assert_eq!(
        ask(&erased, read(3, 0x100)).await,
        read_answer(MEMORY_EXTENDED_SUCCESS, 0x100, &[0xFF, 0x5A, 0xFF])
    );
    // The same memory through the older service shows the same fill.
    assert_eq!(
        ask(
            &erased,
            ApplicationService::MemoryRead {
                number: 1,
                address: 0x102
            }
        )
        .await,
        ApplicationService::MemoryResponse {
            address: 0x102,
            data: vec![0xFF],
        }
    );
}

#[tokio::test]
async fn an_illegal_count_is_refused_with_a_return_code_and_no_data() {
    let device = device(|config| config.max_apdu_length = Some(15));
    assert_eq!(
        ask(&device, read(0, 0x10)).await,
        read_answer(MEMORY_EXTENDED_ERROR, 0x10, &[])
    );
    assert_eq!(
        ask(&device, write(0x10, &[])).await,
        write_answer(MEMORY_EXTENDED_ERROR, 0x10)
    );
    // §3.4.9.1 Error handling: more than Maximum APDU Length - 4 octets.
    assert_eq!(
        ask(&device, read(12, 0x10)).await,
        read_answer(MEMORY_EXTENDED_LENGTH_EXCEEDS_MAX_APDU_LENGTH, 0x10, &[])
    );
    assert_eq!(
        ask(&device, read(11, 0x10)).await,
        read_answer(MEMORY_EXTENDED_SUCCESS, 0x10, &[0; 11])
    );
    assert_eq!(
        ask(&device, write(0x10, &[0; 251])).await,
        write_answer(MEMORY_EXTENDED_LENGTH_EXCEEDS_MAX_APDU_LENGTH, 0x10)
    );
    assert_eq!(
        ask(&device, write(0x10, &[0; 12])).await,
        write_answer(MEMORY_EXTENDED_LENGTH_EXCEEDS_MAX_APDU_LENGTH, 0x10)
    );
    assert!(device.memory(0x10, 1)[0].is_none(), "nothing was stored");
}

#[tokio::test]
async fn a_range_past_24_bits_is_a_void_address() {
    let device = device(|_| {});
    // Typed transport callers cannot cause integer overflow before range validation.
    assert_eq!(
        device.memory_extended_refusal(u32::MAX, 2),
        MEMORY_EXTENDED_ADDRESS_VOID
    );
    assert_eq!(
        device.memory_extended_refusal(1 << 24, 1),
        MEMORY_EXTENDED_ADDRESS_VOID
    );
    assert_eq!(
        ask(&device, write(0xFF_FFFF, &[1, 2])).await,
        write_answer(MEMORY_EXTENDED_ADDRESS_VOID, 0xFF_FFFF)
    );
    assert_eq!(
        ask(&device, read(2, 0xFF_FFFF)).await,
        read_answer(MEMORY_EXTENDED_ADDRESS_VOID, 0xFF_FFFF, &[])
    );
    assert_eq!(
        ask(&device, write(0xFF_FFFF, &[1])).await,
        write_answer(MEMORY_EXTENDED_SUCCESS, 0xFF_FFFF)
    );
}

#[tokio::test]
async fn a_partly_protected_range_or_a_low_level_is_access_denied() {
    let guarded = device(|config| config.protected_memory = Some((0x200, 0x210)));
    assert_eq!(
        ask(&guarded, write(0x1FF, &[1, 2])).await,
        write_answer(MEMORY_EXTENDED_ACCESS_DENIED, 0x1FF)
    );
    assert_eq!(
        ask(&guarded, read(4, 0x20E)).await,
        read_answer(MEMORY_EXTENDED_ACCESS_DENIED, 0x20E, &[])
    );
    assert_eq!(guarded.memory(0x1FF, 1), vec![None]);

    let locked = device(|config| config.write_requires_level = 0);
    locked.lock().level = 3;
    assert_eq!(
        ask(&locked, write(0x10, &[1])).await,
        write_answer(MEMORY_EXTENDED_ACCESS_DENIED, 0x10)
    );
    assert_eq!(locked.memory(0x10, 1), vec![None]);
}
