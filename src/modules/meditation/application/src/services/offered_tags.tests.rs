use super::offered_tags;
use crate::commands::create_tag::{CreateTagCommand, CreateTagCommandHandler};
use crate::ports::CommandHandler;
use crate::test_support::TestDeps;

#[tokio::test]
async fn keeps_only_tags_linked_to_a_listed_meditation() {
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
    {
        let mut links = deps.tags.0.tag_links.lock().unwrap();
        links.push((meditation.id(), sleep.id));
        links.push((999, sleep.id));
    }

    let offered = offered_tags(deps.meditations.as_ref(), deps.tags.as_ref())
        .await
        .unwrap();

    let names: Vec<&str> = offered.tags.iter().map(|tag| tag.name.as_str()).collect();
    assert_eq!(names, ["Sleep"]);
    assert_eq!(offered.links.len(), 1);
    assert_eq!(offered.links[&meditation.id()], vec![sleep.id]);
}
