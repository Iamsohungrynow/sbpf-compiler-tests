#![cfg_attr(any(target_arch = "bpf", target_os = "solana"), no_std)]
#[cfg(any(target_arch = "bpf", target_os = "solana"))]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    unsafe { core::hint::unreachable_unchecked() }
}

#[cfg(any(target_arch = "bpf", target_os = "solana"))]
mod program {
    // The only data in rodata, so it is the first thing there. v3 maps rodata
    // at address 0, and Rust assumes no reference is null.
    static X: u64 = 5;

    #[unsafe(no_mangle)]
    pub extern "C" fn entrypoint(_: *mut u8) -> u64 {
        let addr = core::hint::black_box(core::ptr::addr_of!(X)) as u64;
        if addr == 0 {
            return 1;
        }
        match core::hint::black_box(Some(&X)) {
            Some(x) if *x == 5 => 0,
            Some(_) => 2,
            None => 3,
        }
    }
}

#[cfg(test)]
mod tests {
    use harness::{Check, Instruction, Mollusk, Pubkey};

    #[test]
    fn first_static_is_not_at_address_zero() {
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
