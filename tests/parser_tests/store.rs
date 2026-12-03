use eshu::{Cli, CliFlag, StoreSyntax, StoreType};

#[test]
#[ignore = "needs to be fixed"]
fn no_store() {
    let cli = Cli::new("test-cli")
        .add_flag(
            CliFlag::new("no-store")
                .with_flag_char('n')
                .with_short_about("no")
                .with_long_about("no")
                .build()
                .unwrap(),
        )
        .with_version("0.0.0")
        .try_parse_custom(vec![
            "test-cli".to_string(),
            "--no-store".to_string(),
            "value".to_string(),
        ]);
    assert!(cli.is_err());
}

#[test]
fn negative_values() {
    let cli = Cli::new("test-cli")
        .add_flag(
            CliFlag::new("number")
                .with_flag_char('n')
                .with_short_about("numbers")
                .with_long_about("numbers")
                .with_required_store(StoreType::Value, StoreSyntax::Detached)
                .build()
                .unwrap(),
        )
        .add_flag(
            CliFlag::new("number_opt")
                .with_short_about("numbers")
                .with_long_about("numbers")
                .with_store(StoreType::Value, StoreSyntax::Detached)
                .build()
                .unwrap(),
        )
        .add_flag(
            CliFlag::new("float")
                .with_short_about("float")
                .with_long_about("float")
                .with_required_store(StoreType::Value, StoreSyntax::Detached)
                .build()
                .unwrap(),
        )
        .add_flag(
            CliFlag::new("number_at")
                .with_short_about("numbers")
                .with_long_about("numbers")
                .with_required_store(StoreType::Value, StoreSyntax::Attached)
                .build()
                .unwrap(),
        )
        .add_flag(
            CliFlag::new("number_at_opt")
                .with_short_about("numbers")
                .with_long_about("numbers")
                .with_store(StoreType::Value, StoreSyntax::Attached)
                .build()
                .unwrap(),
        )
        .with_version("0.0.0")
        .try_parse_custom(vec![
            "test-cli".to_string(),
            "--number".to_string(),
            "-1".to_string(),
            "--number_opt".to_string(),
            "-1".to_string(),
            "--number_at=-2".to_string(),
            "--number_at_opt=-2".to_string(),
            "--float".to_string(),
            "-3.5".to_string(),
        ]);
    assert!(cli.is_ok());
    let cli = cli.unwrap();
    assert!(cli.is_flag_entered("number"));
    assert!(cli.is_flag_entered("number_opt"));
    assert!(cli.is_flag_entered("number_at"));
    assert!(cli.is_flag_entered("number_at_opt"));
    assert!(cli.is_flag_entered("float"));
    let store = cli.get_flag_store("number").unwrap().as_value().unwrap();
    assert!(store.len() == 1);
    assert!(store[0] == "-1");
    let store = cli
        .get_flag_store("number_opt")
        .unwrap()
        .as_value()
        .unwrap();
    assert!(store.len() == 1);
    assert!(store[0] == "-1");
    let store = cli.get_flag_store("number_at").unwrap().as_value().unwrap();
    assert!(store.len() == 1);
    assert!(store[0] == "-2");
    let store = cli
        .get_flag_store("number_at_opt")
        .unwrap()
        .as_value()
        .unwrap();
    assert!(store.len() == 1);
    assert!(store[0] == "-2");
    let store = cli.get_flag_store("float").unwrap().as_value().unwrap();
    assert!(store.len() == 1);
    assert!(store[0] == "-3.5");
}

#[test]
fn detached_store() {
    let cli = Cli::new("test-cli")
        .add_flag(
            CliFlag::new("a-flag")
                .with_flag_char('a')
                .with_short_about("Testing text")
                .with_long_about("Long testing text \n lorem ipsum")
                .with_store(StoreType::Value, StoreSyntax::Detached)
                .build()
                .unwrap(),
        )
        .add_flag(
            CliFlag::new("port")
                .with_flag_char('p')
                .with_about("Port", "An optional port")
                .with_required_store(StoreType::Value, StoreSyntax::Detached)
                .build()
                .unwrap(),
        )
        .add_flag(
            CliFlag::new("boolean")
                .with_flag_char('b')
                .with_about("Boolean", "Testing bool")
                .build()
                .unwrap(),
        )
        .with_version("0.0.0")
        .try_parse_custom(vec![
            "test".to_string(),
            "-a".to_string(),
            "detachedValue".to_string(),
            "-p".to_string(),
            "8080".to_string(),
            "--port".to_string(),
            "0420".to_string(),
            "-p".to_string(),
            "8081".to_string(),
            "-bp".to_string(),
            "1234".to_string(),
            "-a".to_string(),
            "--port".to_string(),
            "5678".to_string(),
            "-bap".to_string(),
            "9510".to_string(),
        ]);
    assert!(cli.is_ok());
    let cli = cli.unwrap();
    assert!(cli.is_flag_entered("a-flag"));
    assert_eq!(
        cli.get_flag_store("a-flag").unwrap().as_value().unwrap(),
        &vec!["detachedValue".to_string()]
    );
    assert!(cli.is_flag_entered("boolean"));
    assert!(cli.get_flag_store("boolean").unwrap().exists());
    assert!(cli.is_flag_entered("port"));
    assert_eq!(
        cli.get_flag_store("port").unwrap().as_value().unwrap(),
        &vec![
            "8080".to_string(),
            "0420".to_string(),
            "8081".to_string(),
            "1234".to_string(),
            "5678".to_string(),
            "9510".to_string(),
        ]
    );
}

#[test]
fn attached_store() {
    let cli = Cli::new("test-cli")
        .add_flag(
            CliFlag::new("a-flag")
                .with_flag_char('a')
                .with_short_about("Testing text")
                .with_long_about("Long testing text \n lorem ipsum")
                .with_store(StoreType::Value, StoreSyntax::Attached)
                .build()
                .unwrap(),
        )
        .add_flag(
            CliFlag::new("port")
                .with_flag_char('p')
                .with_about("Port", "An optional port")
                .with_required_store(StoreType::Value, StoreSyntax::Attached)
                .build()
                .unwrap(),
        )
        .add_flag(
            CliFlag::new("boolean")
                .with_flag_char('b')
                .with_about("Boolean", "Testing bool")
                .build()
                .unwrap(),
        )
        .with_version("0.0.0")
        .try_parse_custom(vec![
            "test".to_string(),
            "--a-flag=AttachedValue".to_string(),
            "-p=8080".to_string(),
            "--port=0420".to_string(),
            "-p=8081".to_string(),
            "-b".to_string(),
            "-bp=1234".to_string(),
            "-a".to_string(),
            "--port=5678".to_string(),
            "-bap=9510".to_string(),
        ]);
    assert!(cli.is_ok());
    let cli = cli.unwrap();
    assert!(cli.is_flag_entered("a-flag"));
    assert_eq!(
        cli.get_flag_store("a-flag").unwrap().as_value().unwrap(),
        &vec!["AttachedValue".to_string()]
    );
    assert!(cli.is_flag_entered("boolean"));
    assert!(cli.get_flag_store("boolean").unwrap().exists());
    assert!(cli.is_flag_entered("port"));
    assert_eq!(
        cli.get_flag_store("port").unwrap().as_value().unwrap(),
        &vec![
            "8080".to_string(),
            "0420".to_string(),
            "8081".to_string(),
            "1234".to_string(),
            "5678".to_string(),
            "9510".to_string(),
        ]
    );
}
