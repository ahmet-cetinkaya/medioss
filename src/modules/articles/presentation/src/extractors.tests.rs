use axum::{
    body::Body,
    http::{request::Parts, Request, StatusCode},
};
use kernel::{Actor, Role};

use super::*;

fn parts_with(role: Option<Role>) -> Parts {
    let mut parts = Request::builder()
        .body(Body::empty())
        .unwrap()
        .into_parts()
        .0;
    if let Some(role) = role {
        let actor = match role {
            Role::Admin => Actor::new(kernel::UserId::new(1), Role::Admin),
            Role::Member => Actor::new(kernel::UserId::new(2), Role::Member),
        };
        parts.extensions.insert(actor);
    }
    parts
}

#[tokio::test]
async fn current_actor_requires_a_session() {
    assert!(CurrentActor::from_request_parts(&mut parts_with(None), &())
        .await
        .is_err());
    assert!(
        CurrentActor::from_request_parts(&mut parts_with(Some(Role::Member)), &())
            .await
            .is_ok()
    );
}

#[tokio::test]
async fn admin_actor_requires_the_admin_role() {
    assert_eq!(
        AdminActor::from_request_parts(&mut parts_with(None), &())
            .await
            .unwrap_err(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        AdminActor::from_request_parts(&mut parts_with(Some(Role::Member)), &())
            .await
            .unwrap_err(),
        StatusCode::FORBIDDEN
    );
    assert!(
        AdminActor::from_request_parts(&mut parts_with(Some(Role::Admin)), &())
            .await
            .is_ok()
    );
}
