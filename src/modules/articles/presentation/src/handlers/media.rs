use articles_application::commands::delete_orphan_media::DeleteOrphanMediaCommand;
use articles_application::commands::upload_article_media::UploadArticleMediaCommand;
use articles_application::ports::staged_upload::StagedMedia;
use articles_domain::MediaKind;
use axum::{
    body::Body as AxumBody,
    extract::{DefaultBodyLimit, Multipart, Path, State},
    handler::Handler,
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde::Serialize;
use tower_http::limit::RequestBodyLimitLayer;

use crate::extractors::{AdminActor, CurrentActor};
use crate::router::SharedDependencies;
use crate::support::error_mapping::status_for;
use crate::support::multipart_field::{read_field, stage_field};
use crate::support::origin_guard::origin;
use http_range::{parse_range, Unsatisfiable};

/// Multipart overhead allowance on top of the media cap (field names,
/// boundaries, the `kind` field).
const MULTIPART_OVERHEAD_BYTES: usize = 1024 * 1024;

/// Per-kind caps on the file field. The operator's configured ceiling
/// (`max_upload_bytes`) lowers any of them, never raises them.
const MAX_IMAGE_BYTES: usize = 10 * 1024 * 1024;
const MAX_AUDIO_BYTES: usize = 100 * 1024 * 1024;
const MAX_VIDEO_BYTES: usize = 500 * 1024 * 1024;

fn kind_cap(kind: MediaKind, ceiling: usize) -> usize {
    let own = match kind {
        MediaKind::Image => MAX_IMAGE_BYTES,
        MediaKind::Audio => MAX_AUDIO_BYTES,
        MediaKind::Video => MAX_VIDEO_BYTES,
    };
    own.min(ceiling)
}

/// Bytes of the staged upload used as the sniffing window.
const SNIFF_PREFIX_BYTES: usize = 64 * 1024;

/// The `kind` field must be read fully in memory; cap it at a sane length.
const MAX_KIND_FIELD_BYTES: usize = 256;

#[derive(Serialize)]
pub(crate) struct MediaUploadDto {
    id: i64,
    kind: String,
    content_type: String,
    byte_size: i64,
}

/// Body cap for the upload route. `RequestBodyLimitLayer` answers 413 from a
/// declared `Content-Length` over the cap before any body byte is read;
/// `DefaultBodyLimit` raises axum's 2 MiB extractor default and still counts
/// bytes as they stream in.
fn upload_body_limit(max_bytes: usize) -> (DefaultBodyLimit, RequestBodyLimitLayer) {
    let cap = max_bytes.min(MAX_VIDEO_BYTES) + MULTIPART_OVERHEAD_BYTES;
    (DefaultBodyLimit::max(cap), RequestBodyLimitLayer::new(cap))
}

pub(crate) fn register(
    router: Router<SharedDependencies>,
    max_upload_bytes: usize,
) -> Router<SharedDependencies> {
    router
        .route(
            "/articles/media",
            get(list_nothing).post(upload_media.layer(upload_body_limit(max_upload_bytes))),
        )
        .route(
            "/articles/media/{id}",
            get(read_media).delete(delete_orphan),
        )
}

/// `GET /articles/media` is not part of the contract; a plain 404 keeps
/// the method set honest while the route path stays reserved.
async fn list_nothing() -> StatusCode {
    StatusCode::NOT_FOUND
}

async fn upload_media(
    State(deps): State<SharedDependencies>,
    headers: HeaderMap,
    AdminActor(actor): AdminActor,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<MediaUploadDto>), StatusCode> {
    crate::extractors::admin(&actor)?;
    origin(headers, &deps.medioss_origin)?;
    let mut staged: Option<StagedMedia> = None;
    let outcome = receive_and_store(&deps, &mut multipart, &mut staged).await;
    if outcome.is_err() {
        // Whatever was staged before the failure must not linger in tmp.
        if let Some(leftover) = staged {
            let _ = deps.staging.discard(&leftover).await;
        }
    }
    outcome
}

/// Reads the form, stages the file and hands it to the use case. `staged`
/// is set as soon as a file exists so the caller can discard it on failure.
async fn receive_and_store(
    deps: &SharedDependencies,
    multipart: &mut Multipart,
    staged: &mut Option<StagedMedia>,
) -> Result<(StatusCode, Json<MediaUploadDto>), StatusCode> {
    let mut cap = 0;
    let mut declared_kind: Option<MediaKind> = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| StatusCode::BAD_REQUEST)?
    {
        match field.name() {
            // One kind, then one file: a later field could otherwise change the
            // cap after the bytes were accepted.
            Some("kind") if declared_kind.is_some() || staged.is_some() => {
                return Err(StatusCode::BAD_REQUEST);
            }
            Some("file") if staged.is_some() => return Err(StatusCode::BAD_REQUEST),
            Some("kind") => {
                let bytes = read_field(&mut { field }, MAX_KIND_FIELD_BYTES).await?;
                let value = String::from_utf8(bytes).map_err(|_| StatusCode::BAD_REQUEST)?;
                let kind = MediaKind::parse(value.trim()).ok_or(StatusCode::BAD_REQUEST)?;
                cap = kind_cap(kind, deps.max_upload_bytes);
                declared_kind = Some(kind);
            }
            Some("file") => {
                // The kind picks the cap, so it must precede the file.
                if declared_kind.is_none() {
                    return Err(StatusCode::BAD_REQUEST);
                }
                let media = stage_field(&mut { field }, deps.staging.as_ref(), cap).await?;
                *staged = Some(media);
            }
            _ => {
                // Unknown fields are skipped without buffering them.
            }
        }
    }
    let staged = staged.clone().ok_or(StatusCode::BAD_REQUEST)?;
    let declared_kind = declared_kind.ok_or(StatusCode::BAD_REQUEST)?;
    let sniff_bytes = deps
        .staging
        .read_prefix(&staged, SNIFF_PREFIX_BYTES)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    // Images are normalized from their full bytes; audio and video stay on
    // disk. The image cap is enforced again by read_all's bound.
    let image_bytes = if declared_kind == MediaKind::Image {
        Some(
            deps.staging
                .read_all(&staged, cap)
                .await
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
        )
    } else {
        None
    };
    let uploaded = deps
        .upload_media
        .handle(UploadArticleMediaCommand {
            staged,
            declared_kind,
            sniff_bytes,
            image_bytes,
        })
        .await
        .map_err(status_for)?;
    Ok((
        StatusCode::CREATED,
        Json(MediaUploadDto {
            id: uploaded.id,
            kind: uploaded.kind.as_str().to_owned(),
            content_type: uploaded.content_type,
            byte_size: uploaded.byte_size,
        }),
    ))
}

async fn read_media(
    State(deps): State<SharedDependencies>,
    CurrentActor(actor): CurrentActor,
    Path(id): Path<i64>,
    headers: HeaderMap,
) -> Result<Response, StatusCode> {
    let medium = deps
        .media
        .find(id)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;
    // Uploads nobody has published yet are visible to admins only.
    if medium.article_id.is_none() && crate::extractors::admin(&actor).is_err() {
        return Err(StatusCode::NOT_FOUND);
    }
    let (_, total) = deps
        .store
        .open_range(&medium.storage_key, 0, 0)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;
    let range = headers
        .get(header::RANGE)
        .and_then(|value| value.to_str().ok())
        .map(|value| parse_range(value, total));
    let (status, start, length, content_range) = match range {
        Some(Ok(Some(range))) => {
            let start = range.start;
            let end = range.end_inclusive;
            (
                StatusCode::PARTIAL_CONTENT,
                start,
                end - start + 1,
                Some(format!("bytes {start}-{end}/{total}")),
            )
        }
        Some(Err(Unsatisfiable)) => {
            return Ok((
                StatusCode::RANGE_NOT_SATISFIABLE,
                [(header::CONTENT_RANGE, format!("bytes */{total}"))],
            )
                .into_response());
        }
        Some(Ok(None)) | None => (StatusCode::OK, 0, total, None),
    };
    let (reader, _) = deps
        .store
        .open_range(&medium.storage_key, start, length)
        .await
        .map_err(|_| StatusCode::NOT_FOUND)?;
    let articles_application::ports::media::BlobReader(inner) = reader;
    use tokio_util::compat::FuturesAsyncReadCompatExt;
    let mut response = Response::new(AxumBody::from_stream(tokio_util::io::ReaderStream::new(
        inner.compat(),
    )));
    *response.status_mut() = status;
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_str(&medium.content_type)
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
    );
    response
        .headers_mut()
        .insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    response.headers_mut().insert(
        header::CONTENT_LENGTH,
        HeaderValue::from_str(&length.to_string())
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
    );
    if let Some(content_range) = content_range {
        response.headers_mut().insert(
            header::CONTENT_RANGE,
            HeaderValue::from_str(&content_range).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?,
        );
    }
    Ok(response)
}

async fn delete_orphan(
    State(deps): State<SharedDependencies>,
    headers: HeaderMap,
    AdminActor(actor): AdminActor,
    Path(id): Path<i64>,
) -> Result<StatusCode, StatusCode> {
    crate::extractors::admin(&actor)?;
    origin(headers, &deps.medioss_origin)?;
    match deps
        .delete_orphan_media
        .handle(DeleteOrphanMediaCommand { id })
        .await
    {
        Ok(()) => Ok(StatusCode::NO_CONTENT),
        Err(error) => Err(status_for(error)),
    }
}

#[cfg(test)]
#[path = "media.tests.rs"]
mod tests;
