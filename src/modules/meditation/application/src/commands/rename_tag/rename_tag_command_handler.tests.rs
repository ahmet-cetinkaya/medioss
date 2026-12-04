use super::*;
use crate::commands::create_tag::{CreateTagCommand, CreateTagCommandHandler};
use crate::test_support::TestDeps;

async fn tag(deps: &TestDeps, name: &str) -> i64 {
    CreateTagCommandHandler::new(deps.tags.clone())
        .handle(CreateTagCommand { name: name.into() })
        .await
        .unwrap()
        .id
}

#[tokio::test]
async fn rename_keeps_the_id_and_the_links() {
    let deps = TestDeps::new();
    let id = tag(&deps, "Sleep").await;
    deps.tags.0.tag_links.lock().unwrap().push((5, id));
    let handler = RenameTagCommandHandler::new(deps.tags.clone());
    handler
        .handle(RenameTagCommand {
            tag_id: id,
            name: "Evening".into(),
        })
        .await
        .unwrap();
    assert_eq!(deps.tags.0.tags.lock().unwrap()[0].name, "Evening");
    assert_eq!(deps.tags.0.tag_links.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn refuses_another_tags_name_and_an_unknown_id() {
    let deps = TestDeps::new();
    let sleep = tag(&deps, "Sleep").await;
    tag(&deps, "Focus").await;
    let handler = RenameTagCommandHandler::new(deps.tags.clone());
    assert_eq!(
        handler
            .handle(RenameTagCommand {
                tag_id: sleep,
                name: "FOCUS".into()
            })
            .await
            .unwrap_err(),
        ApplicationError::DuplicateTag
    );
    assert_eq!(
        handler
            .handle(RenameTagCommand {
                tag_id: 99,
                name: "New".into()
            })
            .await
            .unwrap_err(),
        ApplicationError::NotFound
    );
}

#[tokio::test]
async fn renaming_a_tag_to_its_own_folded_name_is_allowed() {
    let deps = TestDeps::new();
    let id = tag(&deps, "sleep").await;
    RenameTagCommandHandler::new(deps.tags.clone())
        .handle(RenameTagCommand {
            tag_id: id,
            name: "Sleep".into(),
        })
        .await
        .unwrap();
}
