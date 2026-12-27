use axum::http::Request;
use kernel::{Page, PageLimit};

use super::*;

async fn continuation_of(header: Option<&str>) -> Result<Option<Continuation>, ()> {
    let mut request = Request::builder();
    if let Some(value) = header {
        request = request.header(CONTINUATION_HEADER, value);
    }
    let (mut parts, ()) = request.body(()).expect("request").into_parts();
    ListContinuation::from_request_parts(&mut parts, &())
        .await
        .map(|ListContinuation(continuation)| continuation)
        .map_err(|_| ())
}

#[tokio::test]
async fn the_header_is_read_back_and_damaged_text_is_refused() {
    let key = Continuation::new(["Calm".to_owned(), "3".to_owned()]);

    assert_eq!(continuation_of(None).await, Ok(None));
    assert_eq!(continuation_of(Some(&key.encode())).await, Ok(Some(key)));
    assert_eq!(continuation_of(Some("zz")).await, Err(()));
}

#[test]
fn a_size_outside_the_range_is_refused() {
    assert_eq!(page_limit(None, 12).ok().map(PageLimit::get), Some(12));
    assert_eq!(
        page_limit(Some(100), 12).ok().map(PageLimit::get),
        Some(100)
    );
    assert!(page_limit(Some(0), 12).is_err());
    assert!(page_limit(Some(101), 12).is_err());
}

#[test]
fn a_batch_answers_with_its_continuation_as_text() {
    let next = Continuation::new(["Calm".to_owned()]);
    let page = Page {
        items: vec![1, 2],
        next: Some(next.clone()),
    };

    let response = PageResponse::new(page, |number| number * 10);

    assert_eq!(response.items, [10, 20]);
    assert_eq!(response.next, Some(next.encode()));
}
