//! `FcmChannel` and `FcmTopicChannel`.

use laravel::event::Event;
use laravel::notification;
use laravel_firebase::{FirebaseError, MessageTarget, Messaging, SendReport};

use super::message::FcmMessage;

/// FCM takes at most this many tokens a request: `TOKENS_PER_REQUEST`.
const TOKENS_PER_REQUEST: usize = 500;

/// Sends an [`FcmMessage`] to each of a notifiable's registration tokens: `FcmChannel`.
///
/// The route is the tokens (`routeNotificationForFcm`); with none, nothing is sent. A token FCM
/// refuses doesn't fail the send: it becomes a [`NotificationFailed`] event, as in PHP.
///
/// ```ignore
/// use laravel::notification::Receives;
/// use laravel_notification_channels::fcm::Fcm;
///
/// impl Receives<Fcm> for User {
///     fn route(&self) -> Option<Vec<String>> {
///         self.fcm_token.clone().map(|token| vec![token])
///     }
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Fcm;

/// Sends an [`FcmMessage`] to a topic: `FcmTopicChannel`.
///
/// The route is the topic. An empty route uses the message's own [`topic`](FcmMessage::topic);
/// with neither, nothing is sent. A message FCM refuses doesn't fail the send: it becomes a
/// [`NotificationFailed`] event, as in PHP.
#[derive(Debug, Clone, Copy)]
pub struct FcmTopic;

/// FCM refused a message: Laravel's `NotificationFailed` event with the PHP package's `report`
/// (or `exception`, for a topic).
#[derive(Debug, Clone, Event)]
pub struct NotificationFailed {
    /// `fcm` or `fcm-topic`.
    pub channel: &'static str,
    /// The token or topic the message was for.
    pub target: MessageTarget,
    /// The message.
    pub message: FcmMessage,
    /// FCM's error.
    pub error: FirebaseError,
}

#[notification::channel(name = "fcm")]
impl Fcm {
    async fn send(tokens: Vec<String>, message: FcmMessage) -> laravel::Result<()> {
        if tokens.is_empty() {
            return Ok(());
        }
        let messaging = messaging(&message).await?;
        let cloud_message = message.cloud_message()?;
        for chunk in tokens.chunks(TOKENS_PER_REQUEST) {
            let report = messaging
                .send_multicast(&cloud_message, chunk.iter().cloned(), false)
                .await?;
            for item in report.failures() {
                failed("fcm", &message, item).await?;
            }
        }
        Ok(())
    }
}

#[notification::channel(name = "fcm-topic")]
impl FcmTopic {
    async fn send(topic: String, message: FcmMessage) -> laravel::Result<()> {
        let topic = Some(topic)
            .filter(|topic| !topic.is_empty())
            .or_else(|| message.get_topic().map(str::to_owned))
            .filter(|topic| !topic.is_empty());
        let Some(topic) = topic else {
            return Ok(());
        };
        let messaging = messaging(&message).await?;
        let target = MessageTarget::Topic(topic);
        let cloud_message = FcmMessage::with_target(message.cloud_message()?, target.clone())?;
        match messaging.send(&cloud_message).await {
            Ok(_) => Ok(()),
            Err(error) => match error.downcast_ref::<FirebaseError>() {
                Some(error) => {
                    laravel::event::dispatch(NotificationFailed {
                        channel: "fcm-topic",
                        target,
                        message,
                        error: error.clone(),
                    })
                    .await?;
                    Ok(())
                }
                None => Err(error),
            },
        }
    }
}

/// The default project's messaging, or the one the message chose with `using_project`.
async fn messaging(message: &FcmMessage) -> laravel::Result<Messaging> {
    let firebase = laravel_firebase::firebase().await?;
    Ok(match message.project() {
        Some(project) => firebase.project(Some(project))?.messaging()?,
        None => firebase.messaging()?,
    })
}

async fn failed(channel: &'static str, message: &FcmMessage, report: &SendReport) -> laravel::Result<()> {
    let Some(error) = report.error() else {
        return Ok(());
    };
    laravel::event::dispatch(NotificationFailed {
        channel,
        target: report.target().clone(),
        message: message.clone(),
        error: error.clone(),
    })
    .await
}
