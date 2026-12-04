use super::*;
use crate::test_support::TestDeps;

fn create(name: &str) -> CreateTagCommand {
    CreateTagCommand { name: name.into() }
}

#[tokio::test]
async fn stores_the_tag_with_its_name_as_typed() {
    let deps = TestDeps::new();
    let handler = CreateTagCommandHandler::new(deps.tags.clone());
    let tag = handler.handle(create(" Sleep ")).await.unwrap();
    assert_eq!(tag.name, "Sleep");
    assert_eq!(tag.folded_name, "sleep");
}

#[tokio::test]
async fn refuses_a_name_the_same_rule_treats_as_taken() {
    let deps = TestDeps::new();
    let handler = CreateTagCommandHandler::new(deps.tags.clone());
    handler.handle(create("Işık")).await.unwrap();
    for name in ["işık", "ISIK", " ışık "] {
        assert_eq!(
            handler.handle(create(name)).await.unwrap_err(),
            ApplicationError::DuplicateTag,
            "{name}"
        );
    }
}

#[tokio::test]
async fn refuses_an_invalid_name_without_storing() {
    let deps = TestDeps::new();
    let handler = CreateTagCommandHandler::new(deps.tags.clone());
    assert!(matches!(
        handler.handle(create("")).await,
        Err(ApplicationError::InvalidInput(_))
    ));
    assert!(deps.tags.0.tags.lock().unwrap().is_empty());
}
