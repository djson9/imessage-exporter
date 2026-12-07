use std::fs::write;

use imessage_database::tables::{attachment::Attachment, messages::Message, table::ME};

use crate::{
    Config, Options,
    app::{
        compatibility::attachment_manager::AttachmentManagerMode, contacts::Name,
        export_type::ExportType, test_dir::unique_test_dir,
    },
    exporters::{
        formatter::{MessageFormatter, RenderContext},
        shared::attachment::ExportFile,
    },
};

/// May 18, 2022 00:29:42 UTC
pub(crate) const SAMPLE_DATE: i64 = 674526582885055488;
/// May 18, 2022 01:30:31 UTC
pub(crate) const SAMPLE_DATE_LATER: i64 = 674530231992568192;

/// Config for the given export type with no participants.
pub(crate) fn config(export_type: ExportType) -> Config {
    Config::fake_app(Options::fake_options(export_type))
}

/// Register the local user as participant 0.
pub(crate) fn with_me(config: &mut Config) {
    config.participants.insert(0, Name::fake_name(ME));
    config.real_participants.insert(0, 0);
}

/// Register a contact under `handle` with its own dedup id.
pub(crate) fn with_contact(config: &mut Config, handle: i32, name: &str) {
    config.participants.insert(handle, Name::fake_name(name));
    config.real_participants.insert(handle, handle);
}

/// A message from the local user at `SAMPLE_DATE` in chat 0 with one plain-text body component.
pub(crate) fn sent(text: &str) -> Message {
    let mut message = Config::fake_message_with_text(text);
    message.date = SAMPLE_DATE;
    message.is_from_me = true;
    message.chat_id = Some(0);
    message
}

/// A message from `handle` at `SAMPLE_DATE` with one plain-text body component.
pub(crate) fn received(text: &str, handle: i32) -> Message {
    let mut message = Config::fake_message_with_text(text);
    message.date = SAMPLE_DATE;
    message.handle_id = Some(handle);
    message
}

/// Build an export file for rendering `attachment` after a copy to `relative`
/// under the export root. Use the row's media type.
pub(crate) fn export_file<'a>(
    config: &Config,
    attachment: &'a Attachment,
    relative: &str,
) -> ExportFile<'a> {
    ExportFile {
        path: config.options.export_path.join(relative),
        media_type: attachment.mime_type(),
        name: attachment.filename().unwrap(),
        live_photo_video: None,
    }
}

/// Config for the given export type that copies attachments without converting them.
pub(crate) fn clone_config(export_type: ExportType) -> Config {
    let mut options = Options::fake_options(export_type);
    options.attachment_manager.mode = AttachmentManagerMode::Clone;
    Config::fake_app(options)
}

/// An image attachment with rowid 7 whose still `IMG_0001.HEIC` is written to
/// a fresh directory, with the Live Photo video `IMG_0001.MOV` beside it when
/// `with_video` is set.
pub(crate) fn live_photo_attachment(with_video: bool) -> Attachment {
    let dir = unique_test_dir("live-photo-source");
    let still = dir.join("IMG_0001.HEIC");
    write(&still, b"still").unwrap();
    if with_video {
        write(dir.join("IMG_0001.MOV"), b"video").unwrap();
    }

    let mut attachment = Config::fake_attachment();
    attachment.rowid = 7;
    attachment.filename = Some(still.to_string_lossy().to_string());
    attachment.transfer_name = Some("IMG_0001.HEIC".to_string());
    attachment.uti = Some("public.heic".to_string());
    attachment.mime_type = Some("image/heic".to_string());
    attachment
}

/// Render a top-level message to a string.
pub(crate) fn render<'a>(exporter: &impl MessageFormatter<'a>, message: &Message) -> String {
    let mut out = String::new();
    exporter
        .format_message_into(message, RenderContext::TopLevel, &mut out)
        .unwrap();
    out
}
