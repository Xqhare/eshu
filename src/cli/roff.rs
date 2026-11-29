use crate::{Cli, CliCommand, CliFlag, StoreSyntax, StoreType, utils::RoffString};

use std::fmt::Write as _;

/// Generate a roff manpage
///
/// Only the most basic information is included
pub fn generate_roff_manpage(cli: &Cli) -> RoffString {
    let mut out = RoffString::with_capacity(2048);

    make_th(cli, &mut out);
    make_sh_name(cli, &mut out);
    make_sh_description(cli, &mut out);

    // Top-level Flags
    let local_flags: Vec<&CliFlag> = cli
        .flags
        .iter()
        .filter(|flag| !is_global_flag(flag, &cli.global_flags))
        .collect();
    if !local_flags.is_empty() {
        out.push_str(".SH FLAGS");
        out.push_str(BREAK);
        for flag in local_flags {
            make_flag(flag, &mut out);
        }
    }

    // Global Flags
    if !cli.global_flags.is_empty() {
        out.push_str(".SH GLOBAL FLAGS");
        out.push_str(BREAK);
        for flag in &cli.global_flags {
            make_flag(flag, &mut out);
        }
    }

    // Top-level Commands
    if !cli.sub_commands.is_empty() {
        out.push_str(".SH COMMANDS");
        out.push_str(BREAK);
        for command in &cli.sub_commands {
            make_subcmd(command.as_ref(), &cli.global_flags, &mut out);
        }
    }

    make_author(cli, &mut out);

    out
}

fn is_global_flag(flag: &CliFlag, global_flags: &[CliFlag]) -> bool {
    global_flags
        .iter()
        .any(|global_flag| global_flag.long_flag == flag.long_flag)
}

const SPACE: &str = " ";
const BREAK: &str = "\n";

fn make_th(cli: &Cli, out: &mut RoffString) {
    out.push_str(".TH");
    out.push_str(SPACE);
    out.push_str(&cli.name);
    out.push_str(SPACE);
    out.push('1'); // User commands are always version 1 (like `$ man git`)
    out.push_str(SPACE);
    out.push('"');
    out.push_str(&cli.publish_date);
    out.push('"');
    out.push_str(SPACE);
    out.push('"');
    out.push_str(&cli.version);
    out.push('"');
    out.push_str(SPACE);
    out.push('"');
    out.push_str("User Commands");
    out.push('"');
    out.push_str(BREAK);
}

fn make_sh_name(cli: &Cli, out: &mut RoffString) {
    out.push_str(".SH");
    out.push_str(SPACE);
    out.push_str("NAME");
    out.push_str(BREAK);
    out.push_str(&cli.name);
    out.push_str(BREAK);
}

fn make_sh_description(cli: &Cli, out: &mut RoffString) {
    out.push_str(".SH");
    out.push_str(SPACE);
    out.push_str("DESCRIPTION");
    out.push_str(BREAK);

    // Escape leading dots or quotes in description
    for line in cli.about.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with('.') || trimmed.starts_with('\'') {
            out.push_str("\\&");
        }
        out.push_str(line);
        out.push_str(BREAK);
    }
}
#[expect(
    clippy::let_underscore_must_use,
    reason = "We don't care about the return value"
)]
fn make_flag(flag: &CliFlag, out: &mut RoffString) {
    out.push_str(".TP");
    out.push_str(BREAK);

    let escaped_long = flag.long_flag.replace('-', "\\-");

    // Format store suffix (e.g. =VALUE or =KEY=VALUE)
    let store_suffix = if flag.storing {
        let val_str = match flag.store_type {
            Some(StoreType::Value) => "VALUE",
            Some(StoreType::KeyValue) => "KEY=VALUE",
            None => "", // Shouldn't happen, but dont want to error / crash
        };
        match (flag.store_syntax, flag.required_store) {
            (Some(StoreSyntax::Attached), true) => format!("=\\fI{val_str}\\fR"),
            (Some(StoreSyntax::Attached), false) => format!("[=\\fI{val_str}\\fR]"),
            (Some(StoreSyntax::Detached), true) => format!(" \\fI{val_str}\\fR"),
            (Some(StoreSyntax::Detached), false) => format!(" [\\fI{val_str}\\fR]"),
            _ => String::new(),
        }
    } else {
        String::new()
    };

    if let Some(c) = flag.flag_char {
        // Format as: \fB\-c\fR, \fB\-\-long\-flag\fR[suffix]
        let _ = write!(
            out,
            "\\fB\\-{c}\\fR, \\fB\\-\\-{escaped_long}\\fR{store_suffix}"
        );
    } else {
        // Format as: \fB\-\-long\-flag\fR[suffix]
        let _ = write!(out, "\\fB\\-\\-{escaped_long}\\fR{store_suffix}");
    }
    out.push_str(BREAK);

    // Build descriptions
    let mut desc = flag.short_about.clone();
    if !flag.long_about.is_empty() {
        if !desc.is_empty() {
            desc.push(' ');
        }
        desc.push_str(&flag.long_about);
    }

    for line in desc.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with('.') || trimmed.starts_with('\'') {
            out.push_str("\\&");
        }
        out.push_str(line);
        out.push_str(BREAK);
    }
}

#[expect(
    clippy::let_underscore_must_use,
    reason = "We don't care about the return value"
)]
fn make_subcmd(cmd: &dyn CliCommand, global_flags: &[CliFlag], out: &mut RoffString) {
    out.push_str(".TP");
    out.push_str(BREAK);
    let _ = write!(out, "\\fB{}\\fR", cmd.name());
    out.push_str(BREAK);

    // Subcommand description (short_about + long_about)
    let mut desc = cmd.short_about();
    let long_about = cmd.long_about();
    if !long_about.is_empty() {
        if !desc.is_empty() {
            desc.push(' ');
        }
        desc.push_str(&long_about);
    }

    for line in desc.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with('.') || trimmed.starts_with('\'') {
            out.push_str("\\&");
        }
        out.push_str(line);
        out.push_str(BREAK);
    }

    // Check if there are flags or subcommands inside this command
    let local_flags: Vec<&CliFlag> = cmd
        .flags()
        .iter()
        .filter(|flag| !is_global_flag(flag, global_flags))
        .collect();
    let has_flags = !local_flags.is_empty();
    let subcmds = cmd.subcommands();
    let has_subcmds = !subcmds.is_empty();

    if has_flags || has_subcmds {
        out.push_str(".RS");
        out.push_str(BREAK);

        if has_flags {
            out.push_str(".SS FLAGS");
            out.push_str(BREAK);
            for flag in local_flags {
                make_flag(flag, out);
            }
        }

        if has_subcmds {
            out.push_str(".SS COMMANDS");
            out.push_str(BREAK);
            for subcmd in subcmds {
                make_subcmd(subcmd.as_ref(), global_flags, out);
            }
        }

        out.push_str(".RE");
        out.push_str(BREAK);
    }
}

fn make_author(cli: &Cli, out: &mut RoffString) {
    if !cli.author.is_empty() {
        out.push_str(".SH AUTHOR");
        out.push_str(BREAK);

        for line in cli.author.lines() {
            let trimmed = line.trim_start();
            if trimmed.starts_with('.') || trimmed.starts_with('\'') {
                out.push_str("\\&");
            }
            out.push_str(line);
            out.push_str(BREAK);
        }
    }
}
