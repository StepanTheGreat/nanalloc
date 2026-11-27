#![cfg_attr(target_arch = "wasm32", no_std)]

#[cfg(all(test, not(target_arch = "wasm32")))]
extern crate std;

#[cfg(all(not(test), not(target_arch = "wasm32")))]
compile_error!("nanalloc can only be used in wasm32 contexts");

mod alloc;
mod buddytree;
mod util;
mod wasm;

pub use alloc::NanAlloc;

#[cfg(all(target_arch = "wasm32", feature = "size_test"))]
mod size_test;

#[cfg(all(target_arch = "wasm32", feature = "test_runner"))]
mod test_runner;