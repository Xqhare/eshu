#![doc = include_str!("../README.md")]
#![warn(missing_docs)]
#![warn(clippy::pedantic)]
#![warn(clippy::all)]
#![warn(clippy::restriction)]
#![expect(
    clippy::missing_docs_in_private_items,
    clippy::print_stdout,
    clippy::implicit_return,
    clippy::single_call_fn,
    clippy::str_to_string,
    clippy::question_mark_used,
    clippy::indexing_slicing,
    clippy::pattern_type_mismatch,
    clippy::arbitrary_source_item_ordering,
    clippy::doc_paragraphs_missing_punctuation,
    clippy::exhaustive_enums,
    clippy::min_ident_chars,
    clippy::missing_trait_methods,
    clippy::as_conversions,
    clippy::shadow_reuse,
    clippy::blanket_clippy_restriction_lints,
    clippy::doc_include_without_cfg,
    clippy::std_instead_of_alloc,
    clippy::std_instead_of_core,
    clippy::exit,
    clippy::pub_use,
    clippy::field_scoped_visibility_modifiers,
    clippy::single_char_lifetime_names,
    clippy::mod_module_files,
    reason = "Ignored warnings"
)]

mod arg_parser;
mod cli;
mod control;
mod error;
mod utils;

pub use cli::{Cli, builder::CliBuilder};
pub use control::*;
pub use error::EshuErrorKind;
pub use utils::MAX_HELP_TEXT_WIDTH;
pub use utils::Store;
