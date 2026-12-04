use super::*;
use crate::commands::create_tag::{CreateTagCommand, CreateTagCommandHandler};
use crate::test_support::TestDeps;

#[tokio::test]
async fn delete_removes_the_tag_and_every_link_but_keeps_meditations() {
    let deps = TestDeps::new();
    let meditation = deps.seeded_meditation().await;
    let tag = CreateTagCommandHandler::new(deps.tags.clone())
        .handle(CreateTagCommand {
            name: "Sleep".into(),
        })
        .await
        .unwrap();
    deps.tags
        .0
        .tag_links
        .lock()
        .unwrap()
        .push((meditation.id(), tag.id));
    DeleteTagCommandHandler::new(deps.tags.clone())
        .handle(DeleteTagCommand { tag_id: tag.id })
        .await
        .unwrap();
    assert!(deps.tags.0.tags.lock().unwrap().is_empty());
    assert!(deps.tags.0.tag_links.lock().unwrap().is_empty());
    assert_eq!(deps.meditations.0.meditations.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn deleting_an_unknown_tag_is_not_found() {
    let deps = TestDeps::new();
    let result = DeleteTagCommandHandler::new(deps.tags.clone())
        .handle(DeleteTagCommand { tag_id: 9 })
        .await;
    assert_eq!(result.unwrap_err(), ApplicationError::NotFound);
}
