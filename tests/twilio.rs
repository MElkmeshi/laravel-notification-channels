//! The Twilio channel, ported from the PHP package's `TwilioChannelTest`, `TwilioTest`, and
//! `IntegrationTest` where they map. Twilio's REST API is faked with the framework's HTTP client
//! fake.

use laravel::http::client;
use laravel::notification::{self, Receives};
use laravel::testing::prelude::*;
use laravel_notification_channels::NotificationChannelsServiceProvider;
use laravel_notification_channels::twilio::{
    Twilio, TwilioCallMessage, TwilioConfig, TwilioMessage, TwilioMmsMessage, TwilioRoute, TwilioSmsMessage,
};
use serde_json::json;

pub struct User {
    pub phone_number: String,
    pub alphanumeric: bool,
}

impl Receives<Twilio> for User {
    fn route(&self) -> Option<TwilioRoute> {
        Some(TwilioRoute::new(&self.phone_number).alphanumeric_sender(self.alphanumeric))
    }
}

pub struct Alert(TwilioMessage);

#[laravel::notification]
impl Alert {
    #[via(Twilio)]
    fn twilio(&self, _user: &User) -> TwilioMessage {
        self.0.clone()
    }
}

const MESSAGES: &str = "https://api.twilio.com/2010-04-01/Accounts/ACxxx/Messages.json";

fn configure(envs: &'static [(&'static str, &'static str)]) -> laravel::foundation::ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs(
            [
                ("TWILIO_ACCOUNT_SID", "ACxxx"),
                ("TWILIO_AUTH_TOKEN", "secret"),
                ("TWILIO_FROM", "+31612345678"),
            ]
            .into_iter()
            .chain(envs.iter().copied()),
        )
        .with_providers(|providers| {
            providers.add(NotificationChannelsServiceProvider);
        })
}

fn create_app() -> Application {
    configure(&[]).create()
}

fn user() -> User {
    User {
        phone_number: "+22222222222".to_owned(),
        alphanumeric: false,
    }
}

#[laravel::test(app = create_app)]
async fn it_sends_a_text_message(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with("api.twilio.com/*", json!({ "sid": "SM1" }));

    let message = TwilioSmsMessage::create("  Message text  ")
        .status_callback("https://example.com/status")
        .max_price(0.05)
        .force_delivery(false)
        .provide_feedback(true);
    notification::to(&user()).send(Alert(message.into())).await?;

    http.assert_sent(|request| {
        let data = request.data();
        request.url() == MESSAGES
            && request.has_header("authorization", "Basic QUN4eHg6c2VjcmV0")
            && data["To"] == "+22222222222"
            && data["From"] == "+31612345678"
            && data["Body"] == "Message text"
            && data["StatusCallback"] == "https://example.com/status"
            && data["MaxPrice"] == "0.05"
            && data["ProvideFeedback"] == "true"
            && data.get("ForceDelivery").is_none()
    });
    Ok(())
}

#[laravel::test(app = create_app)]
async fn it_sends_mms_and_makes_calls(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with("api.twilio.com/*", json!({ "sid": "X" }));

    let mms = TwilioMmsMessage::create("Picture").media_url("https://example.com/a.png");
    notification::to(&user()).send(Alert(mms.into())).await?;
    let call = TwilioCallMessage::create("https://example.com/twiml.xml")
        .from("+15555550000")
        .method("GET")
        .status(TwilioCallMessage::STATUS_CANCELED);
    notification::to(&user()).send(Alert(call.into())).await?;

    http.assert_sent(|request| request.url() == MESSAGES && request.data()["MediaUrl"] == "https://example.com/a.png");
    http.assert_sent(|request| {
        let data = request.data();
        request.url() == "https://api.twilio.com/2010-04-01/Accounts/ACxxx/Calls.json"
            && data["Url"] == "https://example.com/twiml.xml"
            && data["From"] == "+15555550000"
            && data["Method"] == "GET"
            && data.get("Status").is_none()
    });
    Ok(())
}

#[laravel::test(app = create_app)]
async fn a_string_becomes_a_text_message(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with("api.twilio.com/*", json!({}));
    notification::to(&user()).send(Alert("Hello".into())).await?;
    http.assert_sent(|request| request.data()["Body"] == "Hello");
    Ok(())
}

fn create_with_options() -> Application {
    configure(&[
        ("TWILIO_ALPHA_SENDER", "Rivervo"),
        ("TWILIO_SMS_SERVICE_SID", "MGxxx"),
        ("TWILIO_SHORTEN_URLS", "true"),
        ("TWILIO_DEBUG_TO", "+33333333333"),
        ("TWILIO_USERNAME", "SKxxx"),
        ("TWILIO_PASSWORD", "keysecret"),
    ])
    .create()
}

#[laravel::test(app = create_with_options)]
async fn alphanumeric_sender_service_sid_debug_to_and_api_keys(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with("api.twilio.com/*", json!({}));
    let user = User {
        phone_number: "+22222222222".to_owned(),
        alphanumeric: true,
    };
    notification::to(&user)
        .send(Alert(TwilioSmsMessage::create("Hi").into()))
        .await?;

    http.assert_sent(|request| {
        let data = request.data();
        request.has_header("authorization", "Basic U0t4eHg6a2V5c2VjcmV0")
            && data["To"] == "+33333333333"
            && data["From"] == "Rivervo"
            && data["MessagingServiceSid"] == "MGxxx"
            && data["ShortenUrls"] == "true"
    });
    Ok(())
}

#[laravel::test(app = create_app)]
async fn ignored_error_codes_are_swallowed(_app: Application) {
    let _http = client::fake().with(
        "api.twilio.com/*",
        client::response()
            .status(400)
            .json(json!({ "code": 21211, "message": "Invalid 'To' Phone Number" })),
    );
    notification::to(&user())
        .send(Alert("Hi".into()))
        .await
        .expect("21211 is ignored by default");

    let _http = client::fake().with(
        "api.twilio.com/*",
        client::response()
            .status(400)
            .json(json!({ "code": 21610, "message": "Attempt to send to unsubscribed recipient" })),
    );
    let error = notification::to(&user()).send(Alert("Hi".into())).await.unwrap_err();
    assert!(error.to_string().contains("unsubscribed"), "{error}");
}

fn create_without_from() -> Application {
    configure(&[])
        .with_config(|config, _| config.section_mut::<TwilioConfig>().from = None)
        .create()
}

#[laravel::test(app = create_without_from)]
async fn a_message_without_a_sender_fails(_app: Application) {
    let http = client::fake();
    let error = notification::to(&user()).send(Alert("Hi".into())).await.unwrap_err();
    assert!(error.to_string().contains("Missing `from` number"), "{error}");
    http.assert_nothing_sent();
}

fn create_disabled() -> Application {
    configure(&[("TWILIO_ENABLED", "false")]).create()
}

#[laravel::test(app = create_disabled)]
async fn nothing_is_sent_when_disabled(_app: Application) -> laravel::Result<()> {
    let http = client::fake();
    notification::to(&user()).send(Alert("Hi".into())).await?;
    http.assert_nothing_sent();
    Ok(())
}
