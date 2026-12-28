use chrono::{Duration, Utc};
use meditation_application::ports::{MemberMove, MembershipRepository, MoveDirection, MoveRefusal};

use super::SeaOrmMembershipRepository;
use std::time::Duration as StdDuration;

use sea_orm::{ConnectionTrait, DatabaseConnection, SqlxSqliteConnector};
use sqlx::sqlite::SqlitePoolOptions;

use crate::migrations::migrate;

async fn open() -> DatabaseConnection {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .idle_timeout(None::<StdDuration>)
        .max_lifetime(None::<StdDuration>)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    let connection = SqlxSqliteConnector::from_sqlx_sqlite_pool(pool);
    migrate(&connection).await.unwrap();
    connection
}

#[tokio::test]
async fn add_appends_positions_and_is_idempotent_per_pair() {
    let repository = SeaOrmMembershipRepository::new(open().await);
    let now = Utc::now();

    let first = repository.add(1, 10, now).await.unwrap();
    let second = repository.add(1, 20, now).await.unwrap();
    let again = repository
        .add(1, 10, now + Duration::seconds(5))
        .await
        .unwrap();

    assert_ne!(first, second);
    assert_eq!(first, again);
    let listed = repository.list_by_program(1).await.unwrap();
    let pairs: Vec<(i64, i64)> = listed
        .iter()
        .map(|m| (m.meditation_id, m.position))
        .collect();
    assert_eq!(pairs, vec![(10, 0), (20, 1)]);
    assert_eq!(listed[0].program_id, 1);
    assert_eq!(listed[0].added_at.timestamp(), now.timestamp());
}

#[tokio::test]
async fn positions_are_independent_per_program() {
    let repository = SeaOrmMembershipRepository::new(open().await);
    let now = Utc::now();
    repository.add(1, 10, now).await.unwrap();
    repository.add(2, 10, now).await.unwrap();

    assert_eq!(repository.list_by_program(1).await.unwrap()[0].position, 0);
    assert_eq!(repository.list_by_program(2).await.unwrap()[0].position, 0);
    assert!(repository.list_by_program(3).await.unwrap().is_empty());
}

#[tokio::test]
async fn remove_reports_whether_the_pair_was_a_member() {
    let repository = SeaOrmMembershipRepository::new(open().await);
    repository.add(1, 10, Utc::now()).await.unwrap();

    assert!(!repository.remove(1, 99).await.unwrap());
    assert!(!repository.remove(2, 10).await.unwrap());
    assert!(repository.remove(1, 10).await.unwrap());
    assert!(repository.list_by_program(1).await.unwrap().is_empty());
}

fn down(meditation_id: i64, neighbor_id: Option<i64>) -> MemberMove {
    MemberMove {
        meditation_id,
        direction: MoveDirection::Down,
        neighbor_id,
    }
}

async fn ordered(repository: &SeaOrmMembershipRepository, program_id: i64) -> Vec<i64> {
    repository
        .list_by_program(program_id)
        .await
        .unwrap()
        .iter()
        .map(|member| member.meditation_id)
        .collect()
}

/// Puts every member of the program at one position, as two adds at once can.
async fn share_one_position(connection: &DatabaseConnection, program_id: i64) {
    connection
        .execute_unprepared(&format!(
            "UPDATE meditation_program_memberships SET position = 5 WHERE program_id = {program_id}"
        ))
        .await
        .unwrap();
}

#[tokio::test]
async fn a_move_exchanges_neighbors_also_at_equal_positions() {
    let connection = open().await;
    let repository = SeaOrmMembershipRepository::new(connection.clone());
    for meditation_id in [10, 20, 30] {
        repository.add(1, meditation_id, Utc::now()).await.unwrap();
    }
    repository.add(2, 10, Utc::now()).await.unwrap();
    share_one_position(&connection, 1).await;

    let moved = repository.move_member(1, down(10, Some(20))).await.unwrap();

    assert_eq!(moved, Ok(()));
    assert_eq!(ordered(&repository, 1).await, [20, 10, 30]);
    assert_eq!(repository.list_by_program(2).await.unwrap()[0].position, 0);
}

#[tokio::test]
async fn a_refused_move_stores_nothing() {
    let connection = open().await;
    let repository = SeaOrmMembershipRepository::new(connection.clone());
    for meditation_id in [10, 20, 30] {
        repository.add(1, meditation_id, Utc::now()).await.unwrap();
    }
    share_one_position(&connection, 1).await;

    let changed = repository.move_member(1, down(10, Some(30))).await.unwrap();
    let gone = repository.move_member(1, down(99, None)).await.unwrap();

    assert_eq!(changed, Err(MoveRefusal::NeighborChanged));
    assert_eq!(gone, Err(MoveRefusal::NotMember));
    let positions: Vec<i64> = repository
        .list_by_program(1)
        .await
        .unwrap()
        .iter()
        .map(|member| member.position)
        .collect();
    assert_eq!(positions, [5, 5, 5]);
}

#[tokio::test]
async fn pages_follow_position_then_row_id() {
    let connection = open().await;
    let repository = SeaOrmMembershipRepository::new(connection.clone());
    for meditation_id in [10, 20, 30] {
        repository.add(1, meditation_id, Utc::now()).await.unwrap();
    }
    repository.add(2, 40, Utc::now()).await.unwrap();
    share_one_position(&connection, 1).await;

    let first = repository.list_page(1, None, 2).await.unwrap();
    let last = first.last().unwrap();
    let rest = repository
        .list_page(1, Some((last.position, last.id)), 2)
        .await
        .unwrap();

    let ids: Vec<i64> = first
        .iter()
        .chain(&rest)
        .map(|member| member.meditation_id)
        .collect();
    assert_eq!(ids, [10, 20, 30]);
    assert_eq!(repository.count_by_program(1).await.unwrap(), 3);
}

#[tokio::test]
async fn remove_for_meditation_counts_rows_across_programs() {
    let repository = SeaOrmMembershipRepository::new(open().await);
    let now = Utc::now();
    repository.add(1, 10, now).await.unwrap();
    repository.add(2, 10, now).await.unwrap();
    repository.add(2, 20, now).await.unwrap();

    assert_eq!(repository.remove_for_meditation(10).await.unwrap(), 2);
    assert_eq!(repository.remove_for_meditation(10).await.unwrap(), 0);
    assert_eq!(repository.list_by_program(2).await.unwrap().len(), 1);
}

#[tokio::test]
async fn first_program_for_meditation_is_the_earliest_added() {
    let repository = SeaOrmMembershipRepository::new(open().await);
    let now = Utc::now();
    repository.add(5, 10, now).await.unwrap();
    repository
        .add(3, 10, now - Duration::seconds(30))
        .await
        .unwrap();

    assert_eq!(
        repository.first_program_for_meditation(10).await.unwrap(),
        Some(3)
    );
    assert_eq!(
        repository.first_program_for_meditation(77).await.unwrap(),
        None
    );
}

#[tokio::test]
async fn list_all_holds_the_members_of_every_program() {
    let repository = SeaOrmMembershipRepository::new(open().await);
    repository.add(1, 10, Utc::now()).await.unwrap();
    repository.add(2, 20, Utc::now()).await.unwrap();

    let mut pairs: Vec<(i64, i64)> = repository
        .list_all()
        .await
        .unwrap()
        .iter()
        .map(|member| (member.program_id, member.meditation_id))
        .collect();
    pairs.sort_unstable();

    assert_eq!(pairs, [(1, 10), (2, 20)]);
}
