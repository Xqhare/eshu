use crate::utils::{BREAK, SECTION_BREAK, SPACE, TermWriter, make_flag};
use crate::{Cli, CliCommand, CliFlag};

/// # Note
///
/// For simplicity, ASCII is assumed
pub fn help(cli: &Cli) -> String {
    // Arbitrary cap, should be big enough for most, small, programs (remember it's a string)
    let mut out = TermWriter::new(2048);

    make_header(cli, &mut out);
    make_body(cli, &mut out);
    make_footer(&mut out);

    out.buffer
}

fn is_global_flag(flag: &CliFlag, global_flags: &[CliFlag]) -> bool {
    global_flags
        .iter()
        .any(|global_flag| global_flag.long_flag == flag.long_flag)
}

fn make_body(cli: &Cli, out: &mut TermWriter) {
    out.push_str(&cli.about);
    out.push_str(SECTION_BREAK);

    let local_flags: Vec<&CliFlag> = cli
        .flags
        .iter()
        .filter(|flag| !is_global_flag(flag, &cli.global_flags))
        .collect();

    if !local_flags.is_empty() {
        out.push_str("All available flags:");
        out.push_str(SECTION_BREAK);
        for flag in &local_flags {
            make_flag(flag, out);
            out.push_str(SECTION_BREAK);
        }
        out.buffer
            .truncate(out.buffer.len().saturating_sub(SECTION_BREAK.len()));
    }
    if !cli.global_flags.is_empty() {
        if !local_flags.is_empty() {
            out.push_str(SECTION_BREAK);
            out.push_str(SECTION_BREAK);
        }
        out.push_str("Global flags:");
        out.push_str(SECTION_BREAK);
        for global_flag in &cli.global_flags {
            make_flag(global_flag, out);
            out.push_str(SECTION_BREAK);
        }
        out.buffer
            .truncate(out.buffer.len().saturating_sub(SECTION_BREAK.len()));
    }
    if !cli.sub_commands.is_empty() {
        if !local_flags.is_empty() || !cli.global_flags.is_empty() {
            out.push_str(SECTION_BREAK);
            out.push_str(SECTION_BREAK);
        }
        out.push_str("All available commands:");
        out.push_str(SECTION_BREAK);
        for command in &cli.sub_commands {
            make_subcmd(command.as_ref(), &cli.global_flags, out);
            out.push_str(SECTION_BREAK);
        }
        out.buffer
            .truncate(out.buffer.len().saturating_sub(SECTION_BREAK.len()));
    }
    out.push_str(SECTION_BREAK);
}

fn make_subcmd(cmd: &dyn CliCommand, global_flags: &[CliFlag], out: &mut TermWriter) {
    out.push_str(SPACE);
    out.push_str(&cmd.name());
    if let Some(alias) = cmd.alias() {
        out.pad_to_column(1);
        out.push_str(SPACE);
        out.push_str("Alias: ");
        out.push_str(&alias);
        out.push_str(SPACE);
    }
    out.pad_to_column(3);
    out.wrap_text(&format!("{}\n{}", cmd.short_about(), cmd.long_about()), 3);
    out.push_str(BREAK);
    let local_flags: Vec<&CliFlag> = cmd
        .flags()
        .iter()
        .filter(|flag| !is_global_flag(flag, global_flags))
        .collect();
    if !local_flags.is_empty() {
        out.push_str("All available flags for this command:");
        out.push_str(SECTION_BREAK);
        for flag in local_flags {
            make_flag(flag, out);
            out.push_str(SECTION_BREAK);
        }
        out.buffer
            .truncate(out.buffer.len().saturating_sub(SECTION_BREAK.len()));
    }
    let sub_commands = cmd.subcommands();
    if !sub_commands.is_empty() {
        out.push_str("All available sub-commands for this command:");
        out.push_str(SECTION_BREAK);
        for command in sub_commands {
            make_subcmd(command.as_ref(), global_flags, out);
            out.push_str(SECTION_BREAK);
        }
        out.buffer
            .truncate(out.buffer.len().saturating_sub(SECTION_BREAK.len()));
    }
    out.push_str(BREAK);
}

fn make_header(cli: &Cli, out: &mut TermWriter) {
    out.push_str(&cli.name.clone());
    out.push_str(BREAK);
    out.push_str(&format!("Version: {}", cli.version));
    out.push_str(SECTION_BREAK);
}

fn make_footer(out: &mut TermWriter) {
    out.wrap_text(
        &format!(
            "This CLI experience is powered by Eshu, version '{}'.\nFor more information, visit https://github.com/Xqhare/eshu",
            env!("CARGO_PKG_VERSION"),
        ),
        0,
    );
}
