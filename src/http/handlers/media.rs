use laravel::http::{Created, NoContent, UploadedFile};
use laravel::model::create;
use laravel::prelude::*;
use laravel::storage;
use serde::Serialize;

use crate::models::{Media, MediaKind, MediaPolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct Upload {
    #[validate(
        required,
        mimes("jpg", "png", "gif", "mp4", "mov", "avi", "mkv"),
        max_kilobytes(102_400)
    )]
    file: UploadedFile,
    #[validate(min_value(0))]
    width: Option<i32>,
    #[validate(min_value(0))]
    height: Option<i32>,
    #[validate(min_value(0))]
    duration: Option<f64>,
}

#[derive(Serialize)]
pub struct StoredMedia {
    #[serde(flatten)]
    media: Media,
    url: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<Upload>,
) -> laravel::Result<Created<StoredMedia>> {
    let is_video = input
        .file
        .content_type()
        .is_some_and(|content_type| content_type.starts_with("video/"));
    let (kind, folder) = if is_video {
        (MediaKind::Video, "media/videos")
    } else {
        (MediaKind::Image, "media/images")
    };

    let size = input.file.size() as i64;
    let path = input.file.store(folder).disk("public").await?;
    let media = create!(Media {
        user: &user,
        path: &path,
        kind,
        size,
        width: input.width,
        height: input.height,
        duration: input.duration,
    })
    .await?;

    Ok(Created(StoredMedia {
        media,
        url: storage::disk("public")?.url(&path).await?,
    }))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, media: Media) -> laravel::Result<NoContent> {
    user.authorize(MediaPolicy::delete, &media).await?;

    let path = media.path.clone();
    media.delete().await?;
    storage::disk("public")?.delete(&path).await?;

    Ok(NoContent)
}
