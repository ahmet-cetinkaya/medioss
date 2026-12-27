use super::*;
use crate::commands::create_tag::{CreateTagCommand, CreateTagCommandHandler};
use crate::ports::CommandHandler;
use crate::test_support::TestDeps;

#[tokio::test]
async fn lists_every_tag_with_its_count_including_unused_ones() {
    let deps = TestDeps::new();
    let create = CreateTagCommandHandler::new(deps.tags.clone());
    let sleep = create
        .handle(CreateTagCommand {
            name: "Sleep".into(),
        })
        .await
        .unwrap();
    create
        .handle(CreateTagCommand {
            name: "Focus".into(),
        })
        .await
        .unwrap();
    deps.tags
        .0
        .tag_links
        .lock()
        .unwrap()
        .extend([(1, sleep.id), (2, sleep.id)]);
    let listed = ListTagsQueryHandler::new(deps.tags.clone())
        .handle(ListTagsQuery::default())
        .await
        .unwrap();
    let rows: Vec<(&str, usize)> = listed
        .items
        .iter()
        .map(|tag| (tag.name.as_str(), tag.meditation_count))
        .collect();
    assert_eq!(rows, [("Focus", 0), ("Sleep", 2)]);
}
