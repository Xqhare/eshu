use std::{
    collections::BTreeMap,
    env::args_os,
    fmt::{Result, Write},
    io::stdout,
    os::fd::AsRawFd as _,
};

use athena::{Array, Object, XffValue, system::terminal_size};

use crate::{CliFlag, StoreSyntax, StoreType};
#[expect(
    clippy::let_underscore_must_use,
    reason = "Dont want to make this error"
)]
pub fn make_flag(flag: &CliFlag, out: &mut TermWriter) {
    out.push_str(SPACE);

    if let Some(short) = &flag.flag_char {
        let _ = write!(out, "-{short}");
    } else {
        out.push_str(SPACE); // Spaces for missing short flag
        out.push_str(SPACE);
    }

    out.pad_to_column(1);
    let _ = write!(out, "--{}", flag.long_flag);

    out.pad_to_column(2);
    if flag.storing {
        if !out.buffer.ends_with(' ') {
            out.buffer.push(' ');
        }
        out.push_str("Usage: ");
        make_flag_syntax(flag, out);
    }

    out.push_str(BREAK);
    out.pad_to_column(3);
    out.wrap_text(&flag.short_about, 3);
    out.push_str(BREAK);

    if !flag.long_flag.is_empty() {
        out.pad_to_column(3);
        out.wrap_text(&flag.long_about, 3);
        out.push_str(BREAK);
    }
}

fn make_flag_syntax(flag: &CliFlag, out: &mut TermWriter) {
    // Format store suffix (e.g. =VALUE or =KEY=VALUE)
    let store_suffix = if flag.storing {
        let val_str = match flag.store_type {
            Some(StoreType::Value) => "VALUE",
            Some(StoreType::KeyValue) => "KEY=VALUE",
            None => "", // Shouldn't happen, but dont want to error / crash
        };
        match (flag.store_syntax, flag.required_store) {
            (Some(StoreSyntax::Attached), true) => format!("={val_str}"),
            (Some(StoreSyntax::Attached), false) => format!("[={val_str}]"),
            (Some(StoreSyntax::Detached), true) => format!(" {val_str}"),
            (Some(StoreSyntax::Detached), false) => format!(" [{val_str}]"),
            _ => String::new(),
        }
    } else {
        String::new()
    };
    if let Some(c) = flag.flag_char {
        out.push_str("-");
        out.push_str(&c.to_string());
        out.push_str(&store_suffix);
        out.push_str(SPACE);
    } else {
        out.push_str(SPACE);
        out.push_str(SPACE);
        for _ in store_suffix.chars() {
            out.push_str(SPACE);
        }
        out.push_str(SPACE);
    }

    out.push_str("--");
    out.push_str(&flag.long_flag);
    out.push_str(&store_suffix);
}
/// Helper struct for indentation
struct Indentation {
    /// The maximum width to display text to
    pub max_width: usize,
    /// The amount of indentation per level
    pub amount: usize,
}
pub(in crate) const BREAK: &str = "\n";
pub(in crate) const SECTION_BREAK: &str = "\n\n";
pub(in crate) const SPACE: &str = " ";

/// Maximum text width the `help` message is displayed with. Cannot be changed.
pub const MAX_HELP_TEXT_WIDTH: u16 = 90;

impl Indentation {
    /// Create a new indentation instance
    pub fn new() -> Indentation {
        let (_, max_width) = terminal_size(stdout().as_raw_fd())
            .unwrap_or((0, MAX_HELP_TEXT_WIDTH))
            .min((0, MAX_HELP_TEXT_WIDTH));
        let amount = max_width.saturating_div(3).clamp(1, 10) as usize;
        Indentation {
            max_width: max_width as usize,
            amount,
        }
    }
}

/// Helper struct for writing the help buffer
///
/// Takes care of indentation, wrapping, etc
#[expect(clippy::partial_pub_fields, reason = "API")]
pub struct TermWriter {
    /// The buffer, use as final output
    pub buffer: String,
    /// The current column
    current_col: usize,
    /// The indentation helper
    indent: Indentation,
}

impl TermWriter {
    /// Creates a new `TermWriter`
    pub fn new(string_capacity: usize) -> Self {
        Self {
            buffer: String::with_capacity(string_capacity),
            current_col: 0,
            indent: Indentation::new(),
        }
    }

    /// Pushes text and automatically updates the column counter
    pub fn push_str(&mut self, s: &str) {
        self.buffer.push_str(s);

        if let Some(last_line) = s.rsplit('\n').next() {
            if s.contains('\n') {
                self.current_col = last_line.chars().count();
            } else {
                self.current_col = self.current_col.saturating_add(last_line.chars().count());
            }
        }
    }

    /// Pads the current line with spaces until it hits the target column
    pub fn pad_to_column(&mut self, target_level: usize) {
        let target = self.indent.amount.saturating_mul(target_level);
        let padding_needed = target.saturating_sub(self.current_col);
        for _ in 0..padding_needed {
            self.buffer.push(' ');
        }
        self.current_col = self.current_col.saturating_add(padding_needed);
    }

    /// Zero-dependency text wrapping
    #[expect(
        unused_assignments,
        reason = "`line_start = true` should be needed for the next word loop iteration"
    )]
    #[expect(clippy::else_if_without_else, reason = "Its fine, dont do anything")]
    pub fn wrap_text(&mut self, text: &str, target_level: usize) {
        for line in text.lines() {
            let mut line_start = true;
            for word in line.split_whitespace() {
                let word_len = word.chars().count();

                // If adding this word exceeds the terminal width, wrap to next line
                if self.current_col.saturating_add(word_len).saturating_add(1)
                    > self.indent.max_width
                {
                    self.push_str("\n");
                    self.pad_to_column(target_level);
                    line_start = true; // Needed for next loop
                } else if !line_start {
                    // Add a space between words if we aren't at the start of a wrapped line
                    self.push_str(" ");
                }

                self.push_str(word);
                line_start = false;
            }
            self.push_str("\n");
            self.pad_to_column(target_level);
        }
    }
}

impl Write for TermWriter {
    fn write_str(&mut self, s: &str) -> Result {
        self.push_str(s);
        Ok(())
    }
}
/// Check if a string starts with a dash `-`
pub fn starts_with_dash(s: &str) -> bool {
    s.starts_with('-')
}

/// Check if a string contains whitespace
pub fn contains_whitespace(s: &str) -> bool {
    for char in s.chars() {
        if char.is_whitespace() {
            return true;
        }
    }
    false
}

/// Check if an argument is a positional argument
///
/// A positional argument is an argument that does not start with a dash OR is a negative number if
/// it does start with a dash.
pub fn is_positional(arg: &str) -> bool {
    if starts_with_dash(arg) {
        let mut is_neg_number = true;
        let mut dot_found = false;
        for char in arg.chars().skip(1) {
            if !char.is_ascii_digit() {
                if char == '.' {
                    if dot_found {
                        is_neg_number = false;
                    } else {
                        dot_found = true;
                    }
                } else {
                    is_neg_number = false;
                }
            }
        }
        is_neg_number
    } else {
        true
    }
}

/// Get the arguments passed to the program
///
/// Assumes the program name is the first argument
/// Also accepts all limitations of using `OsString` and lossy conversion to `String`
pub fn get_params_make_args() -> Vec<String> {
    let args: Vec<String> = args_os()
        .map(|s| s.to_string_lossy().to_string()) // There will be edge cases. Especially
        // cross platform.
        .collect();
    args
}

/// Roff string type alias for Man page returns
pub type RoffString = String;

/// The store of the flag
/// This is returned by the `Cli::parse` function
/// The type of the store is determined by the `CliFlag::store_type`
///
/// Implements `Into<XffValue>`.
///
/// * `Exists` - If the flag does not require a store, this is returned (This is used to indicate
///   that a flag was passed in or exists in the argument stream).
/// * `Value` - A `Vec<String>` (All flags can be passed multiple times. It is up to the implementation how exactly to handle multiple passed values.)
/// * `KeyValue` - A `BTreeMap<String, String>` (All flags can be passed multiple times. It is up to the implementation how exactly to handle multiple passed key-value pairs.)
#[derive(Debug)]
pub enum Store {
    /// The flag was passed in
    ///
    /// Can be cast to `XffValue::Boolean(true)` via `Into<XffValue>`
    Exists,
    /// These values were passed in
    ///
    /// Can be cast to `XffValue::Array` via `Into<XffValue>`
    Value(Vec<String>),
    /// These key-value pairs were passed in
    ///
    /// Can be cast to `XffValue::Object` via `Into<XffValue>`
    KeyValue(BTreeMap<String, String>),
}

impl From<Store> for XffValue {
    #[inline]
    fn from(val: Store) -> Self {
        match val {
            Store::Exists => XffValue::from(true),
            Store::Value(val) => {
                let mut out = Array::new();
                for inner_val in val {
                    out.push(XffValue::from(inner_val));
                }
                XffValue::from(out)
            }
            Store::KeyValue(val) => {
                let mut out = Object::new();
                for (key, inner_val) in val {
                    out.insert(key, XffValue::from(inner_val));
                }
                XffValue::from(out)
            }
        }
    }
}

impl Store {
    /// Check if the store exists
    ///
    /// If true, the flag was passed in and no value was provided
    #[must_use]
    #[inline]
    pub fn exists(&self) -> bool {
        match self {
            Store::Exists => true,
            Store::Value(_) | Store::KeyValue(_) => false,
        }
    }
    /// Check if the store is storing a value
    #[must_use]
    #[inline]
    pub fn is_value(&self) -> bool {
        match self {
            Store::Value(_) => true,
            Store::Exists | Store::KeyValue(_) => false,
        }
    }
    /// Check if the store is storing a key-value pair
    #[must_use]
    #[inline]
    pub fn is_key_value(&self) -> bool {
        match self {
            Store::KeyValue(_) => true,
            Store::Exists | Store::Value(_) => false,
        }
    }
    /// Get the stored value
    #[must_use]
    #[inline]
    pub fn as_value(&self) -> Option<&Vec<String>> {
        match self {
            Store::Value(val) => Some(val),
            Store::Exists | Store::KeyValue(_) => None,
        }
    }
    /// Get the stored value as a mutable reference
    #[must_use]
    #[inline]
    pub fn as_mut_value(&mut self) -> Option<&mut Vec<String>> {
        match self {
            Store::Value(val) => Some(val),
            Store::Exists | Store::KeyValue(_) => None,
        }
    }
    /// Get the stored key-value pair
    #[must_use]
    #[inline]
    pub fn as_key_value(&self) -> Option<&BTreeMap<String, String>> {
        match self {
            Store::KeyValue(val) => Some(val),
            Store::Exists | Store::Value(_) => None,
        }
    }
    /// Get the stored key-value pair as a mutable reference
    #[must_use]
    #[inline]
    pub fn as_mut_key_value(&mut self) -> Option<&mut BTreeMap<String, String>> {
        match self {
            Store::KeyValue(val) => Some(val),
            Store::Exists | Store::Value(_) => None,
        }
    }
}
