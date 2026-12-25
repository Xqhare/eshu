use std::rc::Rc;

use eshu::{Cli, CliCmd, CliFlag, StoreSyntax, StoreType};

#[path = "parser_tests/basic.rs"]
mod basic;
#[path = "parser_tests/end_of_flag.rs"]
mod end_of_flag;
#[path = "parser_tests/errors.rs"]
mod errors;
#[path = "parser_tests/key_value.rs"]
mod key_value;
#[path = "parser_tests/regression.rs"]
mod regression;
#[path = "parser_tests/store.rs"]
mod store;
#[path = "parser_tests/xff.rs"]
mod xff;

#[test]
fn aliased_subcmd() {
    let eshu = Cli::new("testing")
        .with_about("a")
        .with_version("0")
        .add_command(Rc::new(
            CliCmd::new("struct")
                .with_about("a", "  a ")
                .add_flag(
                    CliFlag::new("stfu")
                        .with_about("a", "rewr")
                        .build()
                        .unwrap(),
                )
                .with_alias("alias")
                .build()
                .unwrap(),
        ));
    let t = eshu.try_parse_custom(vec!["testing".to_string(), "alias".to_string()]);
    assert!(t.is_ok());
    let t = t.unwrap();
    assert!(t.is_subcommand_entered("struct"));
}

#[test]
fn strays_cmds() {
    let eshu = Cli::new("testing")
        .with_about("a")
        .with_version("0")
        .add_flag(
            CliFlag::new("flag")
                .with_about("a", "a a")
                .with_required_store(StoreType::Value, StoreSyntax::Detached)
                .build()
                .unwrap(),
        )
        .add_command(Rc::new(
            CliCmd::new("struct")
                .with_about("a", "  a ")
                .add_flag(
                    CliFlag::new("stfu")
                        .with_about("a", "rewr")
                        .build()
                        .unwrap(),
                )
                .build()
                .unwrap(),
        ));
    let t = eshu.try_parse_custom(vec![
        "testing".to_string(),
        "struct".to_string(),
        "projectname".to_string(),
    ]);
    assert!(t.is_ok());
    let t = t.unwrap();
    assert!(
        t.get_subcommand_cli("struct")
            .unwrap()
            .get_stray_positional_args()
            .len()
            == 1
    );
    assert!(
        t.get_subcommand_cli("struct")
            .unwrap()
            .get_stray_positional_args()
            == &vec!["projectname".to_string()]
    );
}
#[test]
fn strays_main() {
    let eshu = Cli::new("testing")
        .with_about("a")
        .with_version("0")
        .add_flag(
            CliFlag::new("flag")
                .with_about("a", "a a")
                .with_required_store(StoreType::Value, StoreSyntax::Detached)
                .build()
                .unwrap(),
        );
    let t = eshu.parse_custom(vec!["testing".to_string(), "projectname".to_string()]);
    assert!(t.get_stray_positional_args().len() == 1);
    assert!(t.get_stray_positional_args() == &vec!["projectname".to_string()]);
}
