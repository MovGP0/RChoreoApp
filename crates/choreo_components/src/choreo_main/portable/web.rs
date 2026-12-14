use std::io;

use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;

use super::Document;
use super::Reply;
use super::ResultEvent;

pub(crate) type Handle = JsValue;

#[wasm_bindgen(inline_js = r#"
function optionsFor(ext, description) {
    const mime = {zip:"application/zip",choreo:"application/octet-stream",mp3:"audio/mpeg",svg:"image/svg+xml"}[ext];
    return {types:[{description,accept:{[mime]:["."+ext]}}]};
}
export async function chooseDocument(ext, description) {
    let file, handle;
    try {
        if (window.showOpenFilePicker) {
            [handle] = await window.showOpenFilePicker(optionsFor(ext, description));
            file = await handle.getFile();
        } else {
            file = await new Promise(resolve => {
                const input=document.createElement("input");
                input.type="file";
                input.accept="."+ext;
                input.onchange=()=>resolve(input.files[0]);
                input.oncancel=()=>resolve(null);
                input.click();
            });
        }
        if (!file) return;
        return [file.name,handle,new Uint8Array(await file.arrayBuffer())];
    } catch (e) { if(e.name!=="AbortError") throw e; }
}
export async function writeDocument(name, bytes, handle, description) {
    try {
        const ext=name.split(".").pop().toLowerCase();
        if (handle && await handle.requestPermission({mode:"readwrite"})!=="granted") return;
        if (!handle && window.showSaveFilePicker) {
            handle=await window.showSaveFilePicker({...optionsFor(ext, description),suggestedName:name});
        }
        if (handle) {
            if (!handle.name.toLowerCase().endsWith("."+ext)) throw new Error("."+ext);
            const stream=await handle.createWritable();
            await stream.write(bytes);
            await stream.close();
            return [handle.name,handle];
        }
        const link=document.createElement("a");
        link.href=URL.createObjectURL(new Blob([bytes],{type:ext==="zip"?"application/zip":"application/octet-stream"}));
        link.download=name;
        link.click();
        setTimeout(()=>URL.revokeObjectURL(link.href),30000);
        return [name,undefined];
    } catch (e) { if(e.name!=="AbortError") throw e; }
}
"#)]
extern "C" {
    #[wasm_bindgen(catch,js_name=chooseDocument)]
    async fn choose_document(ext: &str, description: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch,js_name=writeDocument)]
    async fn write_document(
        name: &str,
        bytes: js_sys::Uint8Array,
        handle: JsValue,
        description: &str,
    ) -> Result<JsValue, JsValue>;
}

pub(super) fn pick(ext: &'static str, reply: Reply) {
    spawn_local(async move {
        let strings = crate::nav_bar::translations::nav_bar_translations(crate::i18n::locale());
        match choose_document(ext, strings.file_label(ext)).await {
            Ok(value) if !value.is_undefined() => {
                let fields = js_sys::Array::from(&value);
                let name = fields.get(0).as_string().unwrap_or_default();
                if !super::super::archive::extension(&name, ext) {
                    reply.send(ResultEvent::Error(format!(
                        "{} — .{ext}",
                        io::ErrorKind::InvalidInput
                    )));
                    return;
                }
                let bytes = js_sys::Uint8Array::new(&fields.get(2)).to_vec();
                reply.send(ResultEvent::Opened(Document { name, bytes }, fields.get(1)));
            }
            Err(error) => reply.send(ResultEvent::Error(format!("{error:?}"))),
            _ => {}
        }
    });
}

pub(super) fn save(
    name: String,
    data: Vec<u8>,
    handle: Option<Handle>,
    reply: Reply,
) -> io::Result<()> {
    spawn_local(async move {
        let bytes = js_sys::Uint8Array::from(data.as_slice());
        let strings = crate::nav_bar::translations::nav_bar_translations(crate::i18n::locale());
        let ext = if super::super::archive::extension(&name, "zip") {
            "zip"
        } else {
            "choreo"
        };
        match write_document(
            &name,
            bytes,
            handle.unwrap_or(JsValue::UNDEFINED),
            strings.file_label(ext),
        )
        .await
        {
            Ok(value) if !value.is_undefined() => {
                let fields = js_sys::Array::from(&value);
                reply.send(ResultEvent::Saved(
                    fields.get(0).as_string().unwrap_or(name),
                    fields.get(1),
                ));
            }
            Err(error) => reply.send(ResultEvent::Error(format!("{error:?}"))),
            _ => {}
        }
    });
    Ok(())
}

pub(crate) fn object_url(data: &[u8], mime: &str) -> io::Result<String> {
    let parts = js_sys::Array::new();
    parts.push(&js_sys::Uint8Array::from(data));
    let options = web_sys::BlobPropertyBag::new();
    options.set_type(mime);
    web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &options)
        .and_then(|blob| web_sys::Url::create_object_url_with_blob(&blob))
        .map_err(|e| io::Error::other(format!("{e:?}")))
}
