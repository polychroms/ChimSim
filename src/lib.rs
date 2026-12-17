pub mod app;
pub mod community;
pub mod elements;
pub mod engine;
pub mod i18n;
#[cfg(all(not(target_arch = "wasm32"), feature = "ai"))]
pub mod llm;
#[cfg(all(not(target_arch = "wasm32"), not(feature = "ai")))]
#[path = "llm_stub.rs"]
pub mod llm;
#[cfg(target_arch = "wasm32")]
#[path = "llm_wasm.rs"]
pub mod llm;
pub mod reactions;
pub mod report_pdf;
pub mod rxn_gen;
mod ro_elements;
mod ro_reactions;
mod ro_sub_core_a;
mod ro_sub_core_b;
mod ro_sub_salts_a;
mod ro_sub_salts_b;
mod ro_sub_solutions;
pub mod substances;
pub mod substances_core;
pub mod substances_salts;
pub mod substances_solutions;
pub mod types;
pub mod ui_library;
pub mod ui_ptable;
pub mod ui_style;
pub mod ui_widgets;
