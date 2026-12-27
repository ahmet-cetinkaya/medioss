use super::*;
use crate::commands::create_tag::{CreateTagCommand, CreateTagCommandHandler};
use crate::ports::CommandHandler;
use crate::test_support::TestDeps;

#[tokio::test]
async fn offers_only_tags_carried_by_a_listed_meditation() {
    let deps = TestDeps::new();
    let meditation = deps.seeded_meditation().await;
    let create = CreateTagCommandHandler::new(deps.tags.clone());
    let sleep = create
        .handle(CreateTagCommand {
            name: "Sleep".into(),
        })
        .await
        .unwrap();
    create
        .handle(CreateTagCommand {
            name: "Unused".into(),
        })
        .await
        .unwrap();
    deps.tags
        .0
        .tag_links
        .lock()
        .unwrap()
        .push((meditation.id(), sleep.id));
    // A stale link to a meditation that is not listed offers nothing.
    let ghost = create
        .handle(CreateTagCommand {
            name: "Ghost".into(),
        })
        .await
        .unwrap();
    deps.tags.0.tag_links.lock().unwrap().push((999, ghost.id));

    let offered = ListOfferedTagsQueryHandler::new(deps.meditations.clone(), deps.tags.clone())
        .handle(ListOfferedTagsQuery::default())
        .await
        .unwrap();
    let names: Vec<&str> = offered.items.iter().map(|tag| tag.name.as_str()).collect();
    assert_eq!(names, ["Sleep"]);
}
