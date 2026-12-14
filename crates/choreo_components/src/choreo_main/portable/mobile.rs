use std::io;

use super::Document;
use super::Reply;
use super::ResultEvent;
use robius_file_picker::FileDialog;

pub(crate) type Handle = String;

pub(super) fn pick(extension: &'static str, reply: Reply) {
    let output = reply.clone();
    let mut dialog = FileDialog::new();
    if extension != "choreo" {
        let strings = crate::nav_bar::translations::nav_bar_translations(crate::i18n::locale());
        dialog = dialog.add_filter(strings.file_label(extension), &[extension]);
    }
    let started = dialog.pick_file(move |result| match result {
        Ok(Some(file)) => {
            let name = file.file_name().unwrap_or_default().to_owned();
            if !super::super::archive::extension(&name, extension) {
                output.send(ResultEvent::Error(format!(
                    "{} — .{extension}",
                    io::ErrorKind::InvalidInput
                )));
                return;
            }
            let handle = file
                .uri()
                .map(str::to_owned)
                .or_else(|| file.path().map(|p| p.to_string_lossy().into_owned()))
                .unwrap_or_default();
            match file.read_bytes() {
                Ok(bytes) => output.send(ResultEvent::Opened(Document { name, bytes }, handle)),
                Err(error) => output.send(ResultEvent::Error(error.to_string())),
            }
        }
        Ok(None) => {}
        Err(error) => output.send(ResultEvent::Error(error.to_string())),
    });
    if let Err(error) = started {
        reply.send(ResultEvent::Error(error.to_string()));
    }
}

pub(super) fn save(
    name: String,
    data: Vec<u8>,
    handle: Option<Handle>,
    reply: Reply,
) -> io::Result<()> {
    #[cfg(target_os = "android")]
    if let Some(uri) = handle.as_deref().filter(|s| s.starts_with("content://")) {
        match overwrite(uri, &data) {
            Ok(true) => return Ok(()),
            Ok(false) => {}
            Err(error) => return Err(error),
        }
    }
    #[cfg(target_os = "ios")]
    if let Some(path) = handle
        .as_deref()
        .filter(|s| std::path::Path::new(s).is_file())
    {
        // Only a URL with write access can replace the original. Otherwise export through Files.
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .write(true)
            .truncate(true)
            .open(path)
        {
            use std::io::Write;
            return file.write_all(&data);
        }
    }
    let mime = if super::super::archive::extension(&name, "zip") {
        "application/zip"
    } else {
        "application/octet-stream"
    };
    FileDialog::new()
        .set_file_name(&name)
        .set_mime_type(mime)
        .save_data(data, move |result| match result {
            Ok(Some(file)) => {
                let target = file
                    .uri()
                    .map(str::to_owned)
                    .or_else(|| file.path().map(|p| p.to_string_lossy().into_owned()))
                    .unwrap_or_default();
                reply.send(ResultEvent::Saved(
                    file.file_name().unwrap_or(&name).to_owned(),
                    target,
                ));
            }
            Ok(None) => {}
            Err(error) => reply.send(ResultEvent::Error(error.to_string())),
        })
        .map_err(|e| io::Error::other(e.to_string()))
}

#[cfg(target_os = "android")]
pub(crate) fn cache_dir() -> io::Result<std::path::PathBuf> {
    robius_android_env::with_activity(|env, activity| -> jni_picker::errors::Result<_> {
        let file = env
            .call_method(activity, "getCacheDir", "()Ljava/io/File;", &[])?
            .l()?;
        let path = jni_picker::objects::JString::from(
            env.call_method(file, "getAbsolutePath", "()Ljava/lang/String;", &[])?
                .l()?,
        );
        let value: String = env.get_string(&path)?.into();
        Ok(std::path::PathBuf::from(value))
    })
    .map_err(|e| io::Error::other(e.to_string()))?
    .map_err(io::Error::other)
}

#[cfg(target_os = "android")]
fn overwrite(uri: &str, data: &[u8]) -> io::Result<bool> {
    use jni_picker::objects::JValue;
    // The provider owns the document. Use its granted URI rather than converting it to a path.
    robius_android_env::with_activity(|env, activity| {
        let operation = |env: &mut jni_picker::JNIEnv<'_>| -> jni_picker::errors::Result<bool> {
            let resolver = env
                .call_method(
                    activity,
                    "getContentResolver",
                    "()Landroid/content/ContentResolver;",
                    &[],
                )?
                .l()?;
            let address = env.new_string(uri)?;
            let target = env
                .call_static_method(
                    "android/net/Uri",
                    "parse",
                    "(Ljava/lang/String;)Landroid/net/Uri;",
                    &[JValue::Object(&address)],
                )?
                .l()?;
            let mode = env.new_string("wt")?;
            let bytes = env.byte_array_from_slice(data)?;
            let Ok(stream) = env.call_method(
                resolver,
                "openOutputStream",
                "(Landroid/net/Uri;Ljava/lang/String;)Ljava/io/OutputStream;",
                &[JValue::Object(&target), JValue::Object(&mode)],
            ) else {
                env.exception_clear()?;
                return Ok(false);
            };
            let stream = stream.l()?;
            if stream.is_null() {
                return Ok(false);
            }
            let result = env.call_method(&stream, "write", "([B)V", &[JValue::Object(&bytes)]);
            if result.is_err() {
                env.exception_clear()?;
            }
            env.call_method(stream, "close", "()V", &[])?;
            result?;
            Ok(true)
        };
        let result = operation(env);
        if result.is_err() {
            let _ = env.exception_clear();
        }
        result
    })
    .map_err(|e| io::Error::other(e.to_string()))?
    .map_err(io::Error::other)
}
