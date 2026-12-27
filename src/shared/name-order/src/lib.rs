//! The one order content names are listed in: Turkish alphabet rules, so
//! ç, ğ, ı, İ, ö, ş and ü sit where a Turkish reader looks for them, and a
//! capital letter sorts with its lower-case letter, not before every one.
//!
//! The collation is fixed for the whole instance (locale `tr`, CLDR data
//! compiled into the binary), never the viewer's language, so every viewer
//! sees one order and a list reads the same in every request. Names in other
//! languages that use the Latin alphabet keep their usual order, except for
//! the letters Turkish orders differently (i and ı).

mod name_order;

pub use name_order::{compare_names, first_after_name, sort_by_name};
