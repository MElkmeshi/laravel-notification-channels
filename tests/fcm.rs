//! The FCM channels, ported from the PHP package's `FcmChannelTest`, `FcmTopicChannelTest`,
//! `FcmMessageTest`, and `NotificationTest` where they map. Google's token endpoint and FCM are
//! faked with the framework's HTTP client fake.

use laravel::event;
use laravel::http::client::{self, Request};
use laravel::notification::{self, Receives};
use laravel::testing::prelude::*;
use laravel_firebase::{FirebaseError, FirebaseServiceProvider, MessageTarget};
use laravel_notification_channels::NotificationChannelsServiceProvider;
use laravel_notification_channels::fcm::{Fcm, FcmMessage, FcmNotification, FcmTopic, NotificationFailed};
use serde_json::{Value, json};

pub struct User {
    pub tokens: Vec<String>,
}

impl Receives<Fcm> for User {
    fn route(&self) -> Option<Vec<String>> {
        Some(self.tokens.clone())
    }
}

impl Receives<FcmTopic> for User {
    fn route(&self) -> Option<String> {
        Some(String::new())
    }
}

fn message() -> FcmMessage {
    FcmMessage::create()
        .notification(FcmNotification::create().title("Title").body("Body"))
        .data([("id", "1")])
        .android(json!({ "priority": "high" }))
        .topic("news")
}

pub struct Alert;

#[laravel::notification]
impl Alert {
    #[via(Fcm)]
    fn fcm(&self, _user: &User) -> FcmMessage {
        message()
    }
}

pub struct TopicAlert;

#[laravel::notification]
impl TopicAlert {
    #[via(FcmTopic)]
    fn fcm_topic(&self, _user: &User) -> FcmMessage {
        message()
    }
}

fn create_app() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("FIREBASE_CREDENTIALS", "tests/fixtures/service_account.json")])
        .with_providers(|providers| {
            providers.add(FirebaseServiceProvider);
            providers.add(NotificationChannelsServiceProvider);
        })
        .create()
}

const FCM_SEND: &str = "https://fcm.googleapis.com/v1/projects/project/messages:send";

fn fcm(request: &Request) -> client::FakeResponse {
    if request.data()["message"]["token"] == "expired" {
        return client::response()
            .status(404)
            .json(json!({ "error": { "status": "NOT_FOUND", "message": "Requested entity was not found." } }));
    }
    client::response().json(json!({ "name": "projects/project/messages/1" }))
}

fn fake() -> client::HttpFake {
    client::fake()
        .with(
            "oauth2.googleapis.com/token",
            json!({ "access_token": "t", "expires_in": 3600 }),
        )
        .with("fcm.googleapis.com/*", fcm)
}

#[laravel::test(app = create_app)]
async fn it_sends_to_each_token_and_reports_failures(_app: Application) -> laravel::Result<()> {
    let http = fake();
    let events = event::fake();
    let user = User {
        tokens: vec!["valid".to_owned(), "expired".to_owned()],
    };

    notification::to(&user).send(Alert).await?;

    http.assert_sent(|request| {
        request.url() == FCM_SEND
            && request.data()["message"]
                == json!({
                    "token": "valid",
                    "notification": { "title": "Title", "body": "Body" },
                    "data": { "id": "1" },
                    "android": { "priority": "high" },
                })
    });
    let failed = events.dispatched::<NotificationFailed>();
    assert_eq!(failed.len(), 1);
    assert_eq!(failed[0].target, MessageTarget::Token("expired".to_owned()));
    assert!(matches!(failed[0].error, FirebaseError::NotFound(_)));
    Ok(())
}

#[laravel::test(app = create_app)]
async fn nothing_is_sent_without_tokens(_app: Application) -> laravel::Result<()> {
    let http = fake();
    notification::to(&User { tokens: Vec::new() }).send(Alert).await?;
    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test(app = create_app)]
async fn the_topic_channel_sends_to_the_message_topic(_app: Application) -> laravel::Result<()> {
    let http = fake();
    notification::to(&User { tokens: Vec::new() }).send(TopicAlert).await?;
    http.assert_sent(|request| request.url() == FCM_SEND && request.data()["message"]["topic"] == "news");
    Ok(())
}

#[test]
fn the_message_array_matches_php() {
    assert_eq!(
        Value::Object(message().name("name").token("abc").to_array()),
        json!({
            "name": "name",
            "data": { "id": "1" },
            "token": "abc",
            "topic": "news",
            "notification": { "title": "Title", "body": "Body" },
            "android": { "priority": "high" },
        })
    );
    assert_eq!(
        Value::Object(FcmMessage::create().ios(json!({ "a": 1 })).to_array()),
        json!({ "apns": { "a": 1 } })
    );
}
