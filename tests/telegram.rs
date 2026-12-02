//! The Telegram channel, ported from the PHP package's `TelegramChannelTest`, `TelegramMessageTest`,
//! `TelegramFileTest`, and `TelegramLocationTest` where they map. The Bot API is faked with the
//! framework's HTTP client fake.

use laravel::http::client;
use laravel::notification::{self, Receives};
use laravel::testing::prelude::*;
use laravel_notification_channels::NotificationChannelsServiceProvider;
use laravel_notification_channels::telegram::{
    ButtonStyle, FileType, InlineButton, ParseMode, Telegram, TelegramFile, TelegramLocation, TelegramMessage,
    TelegramPayload,
};
use serde_json::{Value, json};

pub struct User {
    pub chat_id: Option<i64>,
}

impl Receives<Telegram> for User {
    fn route(&self) -> Option<String> {
        self.chat_id.map(|id| id.to_string())
    }
}

pub struct Alert(TelegramPayload);

#[laravel::notification]
impl Alert {
    #[via(Telegram)]
    fn telegram(&self, _user: &User) -> TelegramPayload {
        self.0.clone()
    }
}

fn create_app() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("TELEGRAM_BOT_TOKEN", "123:token")])
        .with_providers(|providers| {
            providers.add(NotificationChannelsServiceProvider);
        })
        .create()
}

const USER: User = User { chat_id: Some(12345) };

#[laravel::test(app = create_app)]
async fn it_sends_a_message(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with("api.telegram.org/*", json!({ "ok": true, "result": {} }));

    let message = TelegramMessage::create("Laravel Notification Channels are awesome!")
        .button("Laravel", "https://laravel.com")
        .button_with_callback("Confirm", "confirm")
        .disable_notification(true);
    notification::to(&USER).send(Alert(message.into())).await?;

    http.assert_sent(|request| {
        let data = request.data();
        request.url() == "https://api.telegram.org/bot123:token/sendMessage"
            && data["chat_id"] == "12345"
            && data["text"] == "Laravel Notification Channels are awesome!"
            && data["parse_mode"] == "Markdown"
            && data["disable_notification"] == "1"
            && serde_json::from_str::<Value>(data["reply_markup"].as_str().unwrap()).unwrap()
                == json!({ "inline_keyboard": [[
                    { "text": "Laravel", "url": "https://laravel.com" },
                    { "text": "Confirm", "callback_data": "confirm" },
                ]] })
    });
    Ok(())
}

#[laravel::test(app = create_app)]
async fn the_message_recipient_and_token_take_precedence(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with("api.telegram.org/*", json!({ "ok": true }));

    let message = TelegramMessage::create("Hi").to("@channel").token("456:other");
    notification::to(&USER).send(Alert(message.into())).await?;

    http.assert_sent(|request| {
        request.url() == "https://api.telegram.org/bot456:other/sendMessage" && request.data()["chat_id"] == "@channel"
    });
    Ok(())
}

#[laravel::test(app = create_app)]
async fn a_message_is_not_sent_when_its_condition_fails(_app: Application) -> laravel::Result<()> {
    let http = client::fake();
    notification::to(&USER)
        .send(Alert(TelegramMessage::create("Hi").send_when(false).into()))
        .await?;
    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test(app = create_app)]
async fn a_long_message_is_sent_in_chunks_with_the_keyboard_last(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with("api.telegram.org/*", json!({ "ok": true }));

    let message = TelegramMessage::create("first line\nsecond line")
        .chunk(12)
        .button("Open", "https://example.com");
    notification::to(&USER).send(Alert(message.into())).await?;

    let sent = http.sent();
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0].data()["text"], "first line");
    assert!(sent[0].data().get("reply_markup").is_none());
    assert_eq!(sent[1].data()["text"], "second line");
    assert!(sent[1].data()["reply_markup"].is_string());
    Ok(())
}

#[laravel::test(app = create_app)]
async fn files_are_sent_by_url_or_uploaded(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with("api.telegram.org/*", json!({ "ok": true }));

    let photo = TelegramFile::create("Caption").photo("https://example.com/photo.png")?;
    notification::to(&USER).send(Alert(photo.into())).await?;
    let document = TelegramFile::create("Report").file_contents(b"%PDF".to_vec(), FileType::Document, "report.pdf");
    notification::to(&USER).send(Alert(document.into())).await?;
    let sticker = TelegramFile::create("ignored").sticker("CAACAgIAAxkBAAE")?;
    notification::to(&USER).send(Alert(sticker.into())).await?;

    http.assert_sent(|request| {
        request.url().ends_with("/sendPhoto")
            && request.data()["photo"] == "https://example.com/photo.png"
            && request.data()["caption"] == "Caption"
    });
    http.assert_sent(|request| {
        request.url().ends_with("/sendDocument")
            && request.has_file("document", "report.pdf")
            && request.data()["caption"] == "Report"
            && request.data()["chat_id"] == "12345"
    });
    // Stickers have no caption.
    http.assert_sent(|request| request.url().ends_with("/sendSticker") && request.data().get("caption").is_none());
    Ok(())
}

#[laravel::test(app = create_app)]
async fn it_sends_a_location(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with("api.telegram.org/*", json!({ "ok": true }));

    let location = TelegramLocation::create(40.5, -74.25).live_period(60);
    notification::to(&USER).send(Alert(location.into())).await?;

    http.assert_sent(|request| {
        let data = request.data();
        request.url().ends_with("/sendLocation")
            && data["latitude"] == "40.5"
            && data["longitude"] == "-74.25"
            && data["live_period"] == "60"
    });
    Ok(())
}

#[laravel::test(app = create_app)]
async fn errors_fail_the_send_and_rate_limits_are_retried(_app: Application) {
    let http = client::fake().with(
        "api.telegram.org/*",
        client::sequence()
            .push(
                client::response()
                    .status(429)
                    .json(json!({ "ok": false, "parameters": { "retry_after": 0 } })),
            )
            .push(json!({ "ok": true })),
    );
    notification::to(&USER)
        .send(Alert("Hi".into()))
        .await
        .expect("retried after the rate limit");
    http.assert_sent_count(2);

    let _http = client::fake().with(
        "api.telegram.org/*",
        client::response()
            .status(400)
            .json(json!({ "ok": false, "description": "Bad Request: chat not found" })),
    );
    let error = notification::to(&USER).send(Alert("Hi".into())).await.unwrap_err();
    assert!(error.to_string().contains("chat not found"), "{error}");
}

#[test]
fn keyboards_and_parse_modes_build_like_php() {
    let message = TelegramMessage::create("Hi")
        .parse_mode(ParseMode::Html)
        .inline_button(
            InlineButton::url("Delete", "https://example.com")
                .columns(1)
                .style(ButtonStyle::Danger),
        )
        .force_reply(true);
    let array = message.to_array();
    assert_eq!(array["parse_mode"], "HTML");
    assert_eq!(
        serde_json::from_str::<Value>(array["reply_markup"].as_str().unwrap()).unwrap(),
        json!({
            "inline_keyboard": [[{ "text": "Delete", "url": "https://example.com", "style": "danger" }]],
            "force_reply": true,
        })
    );
    assert!(
        !TelegramMessage::create("Hi")
            .normal()
            .to_array()
            .contains_key("parse_mode")
    );
    assert_eq!(
        TelegramMessage::create("")
            .parse_mode(ParseMode::MarkdownV2)
            .escaped_line("1.5")
            .get_payload_value("text"),
        Some(json!("1\\.5\n"))
    );
}
