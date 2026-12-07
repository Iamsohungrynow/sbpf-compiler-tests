#![cfg_attr(any(target_arch = "bpf", target_os = "solana"), no_std)]
#[cfg(any(target_arch = "bpf", target_os = "solana"))]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    unsafe { core::hint::unreachable_unchecked() }
}

#[cfg(any(target_arch = "bpf", target_os = "solana"))]
mod program {
    // Both pointers in RECORD target the same field at byte 16, so the
    // linker has to resolve a relocation into the middle of a static.
    #[repr(C)]
    pub struct Record {
        pointers: [&'static u64; 2],
        value: u64,
    }

    static RECORD: Record = Record {
        pointers: [&RECORD.value; 2],
        value: 42,
    };

    #[unsafe(no_mangle)]
    pub extern "C" fn entrypoint(_: *mut u8) -> u64 {
        let record = core::hint::black_box(&RECORD);
        for pointer in record.pointers {
            if !core::ptr::eq(pointer, &record.value) {
                return 1;
            }
            if *pointer != 42 {
                return 2;
            }
        }
        0
    }
}

#[cfg(test)]
mod tests {
    use harness::{Check, Instruction, Mollusk, Pubkey};

    #[test]
    fn pointers_into_a_static_reach_the_field() {
        let program_id: Pubkey = [2u8; 32].into();
        let mollusk = Mollusk::new(&program_id, &harness::program_elf());

        mollusk.process_and_validate_instruction(
            &Instruction {
                program_id,
                accounts: vec![],
                data: vec![],
            },
            &[],
            &[Check::success()],
        );
    }
}
