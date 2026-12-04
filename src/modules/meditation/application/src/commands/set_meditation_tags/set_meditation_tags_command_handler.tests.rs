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

fn handler(deps: &TestDeps) -> SetMeditationTagsCommandHandler {
    SetMeditationTagsCommandHandler::new(deps.meditations.clone(), deps.tags.clone())
}

#[tokio::test]
async fn stores_exactly_the_chosen_tags() {
    let deps = TestDeps::new();
    let meditation = deps.seeded_meditation().await;
    let sleep = tag(&deps, "Sleep").await;
    let focus = tag(&deps, "Focus").await;
    handler(&deps)
        .handle(SetMeditationTagsCommand {
            meditation_id: meditation.id(),
            tag_ids: vec![sleep, focus],
        })
        .await
        .unwrap();
    handler(&deps)
        .handle(SetMeditationTagsCommand {
            meditation_id: meditation.id(),
            tag_ids: vec![focus],
        })
        .await
        .unwrap();
    let links = deps.tags.0.tag_links.lock().unwrap().clone();
    assert_eq!(links, vec![(meditation.id(), focus)]);
}

#[tokio::test]
async fn refuses_an_unknown_meditation_or_tag_without_changing_links() {
    let deps = TestDeps::new();
    let meditation = deps.seeded_meditation().await;
    let sleep = tag(&deps, "Sleep").await;
    assert_eq!(
        handler(&deps)
            .handle(SetMeditationTagsCommand {
                meditation_id: 99,
                tag_ids: vec![sleep]
            })
            .await
            .unwrap_err(),
        ApplicationError::NotFound
    );
    assert_eq!(
        handler(&deps)
            .handle(SetMeditationTagsCommand {
                meditation_id: meditation.id(),
                tag_ids: vec![sleep, 77]
            })
            .await
            .unwrap_err(),
        ApplicationError::InvalidInput("tag does not exist")
    );
    assert!(deps.tags.0.tag_links.lock().unwrap().is_empty());
}
