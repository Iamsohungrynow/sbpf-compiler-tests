#![cfg_attr(any(target_arch = "bpf", target_os = "solana"), no_std)]
#[cfg(any(target_arch = "bpf", target_os = "solana"))]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    unsafe { core::hint::unreachable_unchecked() }
}

#[cfg(any(target_arch = "bpf", target_os = "solana"))]
mod program {
    // `seven` is `mov64 r0, 7` then `exit`, and TABLE holds the address of
    // its `exit`, so the linker has to resolve a rodata relocation into the
    // middle of a function. The pointer is only compared, never called.
    #[unsafe(no_mangle)]
    #[inline(never)]
    pub extern "C" fn seven() -> u64 {
        7
    }

    #[repr(transparent)]
    pub struct Pointer(*const u8);

    unsafe impl Sync for Pointer {}

    static TABLE: Pointer = Pointer((seven as *const u8).wrapping_add(8));

    #[unsafe(no_mangle)]
    pub extern "C" fn entrypoint(_: *mut u8) -> u64 {
        let stored = core::hint::black_box(&TABLE).0 as u64;
        let start = core::hint::black_box(seven as *const u8) as u64;
        if stored != start + 8 {
            return 1;
        }
        core::hint::black_box(seven as extern "C" fn() -> u64)() - 7
    }
}

#[cfg(test)]
mod tests {
    use harness::{Check, Instruction, Mollusk, Pubkey};

    #[test]
    fn pointer_into_a_function_keeps_its_offset() {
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
