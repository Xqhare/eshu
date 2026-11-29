use eshu::{Cli, CliCmd, CliFlag};

#[test]
fn simple_cmd() {
    let cli = Cli::new("test-cli")
        .with_version("0.0.0")
        .add_command(std::rc::Rc::new(
            CliCmd::new("cmd")
                .with_about("short about", "long about")
                .add_flag(
                    CliFlag::new("a-flag")
                        .with_about("short about", "long")
                        .build()
                        .expect("Failed to build flag"),
                )
                .build()
                .expect("Failed"),
        ))
        .try_parse_custom(vec![
            "test-cli".to_string(),
            "cmd".to_string(),
            "--a-flag".to_string(),
        ]);
    assert!(cli.is_ok());
    let cli: Cli = cli.unwrap();
    assert!(!cli.is_flag_entered("a-flag"));
    assert!(cli.is_subcommand_entered("cmd"));
    let inner_cli = cli.get_subcommand_cli("cmd");
    assert!(inner_cli.is_some());
    let inner_cli = inner_cli.unwrap();
    assert!(inner_cli.is_flag_entered("a-flag"));
}

#[test]
fn simple_cmd_empty_input() {
    let cli = Cli::new("test-cli")
        .with_version("0.0.0")
        .add_command(std::rc::Rc::new(
            CliCmd::new("cmd")
                .with_about("short about", "long about")
                .add_flag(
                    CliFlag::new("a-flag")
                        .with_about("short about", "long")
                        .build()
                        .expect("Failed to build flag"),
                )
                .build()
                .expect("Failed"),
        ))
        .try_parse_custom(vec!["test-cli".to_string(), "".to_string()]);
    assert!(cli.is_ok());
    let cli: Cli = cli.unwrap();
    assert!(!cli.is_flag_entered("a-flag"));
    assert!(!cli.is_subcommand_entered("cmd"));
}

#[test]
fn nested_subcommand() {
    let cli = Cli::new("test-cli")
        .with_version("0.0.0")
        .add_command(std::rc::Rc::new(
            CliCmd::new("parent")
                .with_about("parent command", "parent command long")
                .add_subcommand(std::rc::Rc::new(
                    CliCmd::new("child")
                        .with_about("child command", "child command long")
                        .add_flag(
                            CliFlag::new("flag")
                                .with_about("flag", "flag")
                                .build()
                                .unwrap(),
                        )
                        .build()
                        .unwrap(),
                ))
                .build()
                .unwrap(),
        ))
        .try_parse_custom(vec![
            "test-cli".to_string(),
            "parent".to_string(),
            "child".to_string(),
            "--flag".to_string(),
        ]);

    assert!(cli.is_ok());
    let cli = cli.unwrap();
    assert!(cli.is_subcommand_entered("parent"));

    let parent_cli = cli.get_subcommand_cli("parent").unwrap();
    assert!(parent_cli.is_subcommand_entered("child"));

    let child_cli = parent_cli.get_subcommand_cli("child").unwrap();
    assert!(child_cli.is_flag_entered("flag"));

    // Verify isolation: parent should not have parsed the child flag
    assert!(!parent_cli.is_flag_entered("flag"));
}

#[test]
fn unrecognized_subcommand() {
    let cli = Cli::new("test-cli")
        .with_version("0.0.0")
        .add_command(std::rc::Rc::new(
            CliCmd::new("cmd")
                .with_about("cmd", "cmd")
                .add_flag(CliFlag::new("flag").with_about("f", "f").build().unwrap())
                .build()
                .unwrap(),
        ))
        .try_parse_custom(vec!["test-cli".to_string(), "unknown".to_string()]);

    assert!(cli.is_err());
    let err = cli.unwrap_err();
    let leaf_err = err.downcast_ref::<eshu::EshuErrorKind>().unwrap();
    match leaf_err {
        eshu::EshuErrorKind::UnknownArgument(cmd) => {
            assert_eq!(cmd, "unknown");
        }
        _ => panic!("Expected EshuErrorKind::UnknownArgument"),
    }
}

#[test]
fn global_flags_root_and_nested_subcommands() {
    let verbose_flag = CliFlag::new("verbose")
        .with_flag_char('v')
        .with_about("Verbose output", "Print detailed debug information.")
        .build()
        .unwrap();

    let build_cli = |args: Vec<&str>| {
        Cli::new("test-cli")
            .with_version("1.0.0")
            .with_about("CLI with global flags")
            .add_global_flag(verbose_flag.clone())
            .add_command(std::rc::Rc::new(
                CliCmd::new("parent")
                    .with_about("parent command", "parent command long")
                    .add_flag(
                        CliFlag::new("parent-only")
                            .with_about("parent flag", "only on parent")
                            .build()
                            .unwrap(),
                    )
                    .add_subcommand(std::rc::Rc::new(
                        CliCmd::new("child")
                            .with_about("child command", "child command long")
                            .add_flag(
                                CliFlag::new("child-only")
                                    .with_about("child flag", "only on child")
                                    .build()
                                    .unwrap(),
                            )
                            .build()
                            .unwrap(),
                    ))
                    .build()
                    .unwrap(),
            ))
            .try_parse_custom(args.into_iter().map(String::from).collect())
            .unwrap()
    };

    // Root CLI accepts global flag
    let root_cli = build_cli(vec!["test-cli", "--verbose"]);
    assert!(root_cli.is_flag_entered("verbose"));

    // First-level subcommand accepts global flag (short form)
    let parent_root = build_cli(vec!["test-cli", "parent", "-v"]);
    assert!(!parent_root.is_flag_entered("verbose"));
    let parent_cli = parent_root.get_subcommand_cli("parent").unwrap();
    assert!(parent_cli.is_flag_entered("verbose"));

    // Nested subcommand accepts global flag
    let nested_root = build_cli(vec!["test-cli", "parent", "child", "--verbose"]);
    let nested_parent = nested_root.get_subcommand_cli("parent").unwrap();
    let nested_child = nested_parent.get_subcommand_cli("child").unwrap();
    assert!(nested_child.is_flag_entered("verbose"));
    assert!(!nested_parent.is_flag_entered("verbose"));
}

#[test]
fn global_flags_help_documented_once() {
    let verbose_flag = CliFlag::new("verbose")
        .with_flag_char('v')
        .with_about("Verbose output", "Print detailed debug information.")
        .build()
        .unwrap();

    let cli = Cli::new("test-cli")
        .with_version("1.0.0")
        .with_about("CLI with global flags")
        .with_global_flags(vec![verbose_flag.clone()])
        .add_command(std::rc::Rc::new(
            CliCmd::new("first")
                .with_about("First command", "Long first command")
                .add_flag(verbose_flag.clone())
                .add_flag(
                    CliFlag::new("first-flag")
                        .with_about("First flag", "Only on first")
                        .build()
                        .unwrap(),
                )
                .build()
                .unwrap(),
        ))
        .add_command(std::rc::Rc::new(
            CliCmd::new("second")
                .with_about("Second command", "Long second command")
                .add_flag(
                    CliFlag::new("second-flag")
                        .with_about("Second flag", "Only on second")
                        .build()
                        .unwrap(),
                )
                .build()
                .unwrap(),
        ))
        .try_parse_custom(vec!["test-cli".to_string(), "first".to_string()])
        .unwrap();

    let root_help = cli.make_help_string();
    assert!(root_help.contains("Global flags:"));
    assert_eq!(root_help.matches("--verbose").count(), 2); // "--verbose" column + "Usage: -v --verbose"

    // Subcommand help also documents global flags once under "Global flags:" and not twice
    let sub_cli = cli.get_subcommand_cli("first").unwrap();
    let sub_help = sub_cli.make_help_string();
    assert!(sub_help.contains("Global flags:"));
    assert_eq!(sub_help.matches("--verbose").count(), 2);
}
