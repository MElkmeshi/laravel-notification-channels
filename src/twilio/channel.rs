//! `TwilioChannel` and the REST calls of `Twilio`.

use laravel::http::client;
use laravel::notification;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::config::TwilioConfig;
use super::message::{SmsFields, TwilioCallMessage, TwilioMessage};

/// The Twilio REST API.
const API: &str = "https://api.twilio.com/2010-04-01";

/// Sends text messages and makes calls through Twilio: `TwilioChannel`.
///
/// ```ignore
/// use laravel::notification::Receives;
/// use laravel_notification_channels::twilio::{Twilio, TwilioRoute};
///
/// impl Receives<Twilio> for User {
///     fn route(&self) -> Option<TwilioRoute> {
///         self.phone_number.as_deref().map(TwilioRoute::new)
///     }
/// }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Twilio;

/// Where a notifiable receives Twilio messages: `routeNotificationForTwilio` and
/// `canReceiveAlphanumericSender`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TwilioRoute {
    /// The phone number.
    pub to: String,
    /// Whether text messages to this notifiable come from the configured alphanumeric sender:
    /// `canReceiveAlphanumericSender`.
    pub alphanumeric_sender: bool,
}

impl TwilioRoute {
    /// A route to this phone number.
    #[must_use]
    pub fn new(to: impl Into<String>) -> Self {
        Self {
            to: to.into(),
            alphanumeric_sender: false,
        }
    }

    /// Send text messages from the configured alphanumeric sender: `canReceiveAlphanumericSender`.
    #[must_use]
    pub fn alphanumeric_sender(mut self, can_receive: bool) -> Self {
        self.alphanumeric_sender = can_receive;
        self
    }
}

impl From<String> for TwilioRoute {
    fn from(to: String) -> Self {
        Self::new(to)
    }
}

impl From<&str> for TwilioRoute {
    fn from(to: &str) -> Self {
        Self::new(to)
    }
}

/// A message couldn't be sent: `Exceptions\CouldNotSendNotification`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CouldNotSendNotification {
    /// `missingFrom`.
    #[error("Notification was not sent. Missing `from` number.")]
    MissingFrom,
    /// `InvalidConfigException::missingConfig`.
    #[error("Missing config. You must set either the username & password or SID and auth token")]
    MissingConfig,
}

#[notification::channel(name = "twilio")]
impl Twilio {
    async fn send(route: TwilioRoute, message: TwilioMessage) -> laravel::Result<()> {
        deliver(route, message).await
    }
}

async fn deliver(route: TwilioRoute, message: TwilioMessage) -> laravel::Result<()> {
    let config = laravel::config().section::<TwilioConfig>().clone();
    if !config.enabled {
        return Ok(());
    }

    // `TwilioProvider`: the credentials, checked when the client is resolved.
    let (username, password, account_sid) = if config.using_username_password_auth() {
        (
            config.username.clone(),
            config.password.clone(),
            config.account_sid.clone(),
        )
    } else if config.using_token_auth() {
        (
            config.account_sid.clone(),
            config.auth_token.clone(),
            config.account_sid.clone(),
        )
    } else {
        return Err(CouldNotSendNotification::MissingConfig.into());
    };
    let (username, password, account_sid) = (
        username.unwrap_or_default(),
        password.unwrap_or_default(),
        account_sid.unwrap_or_default(),
    );

    let (resource, params) = match params(&route, &message, &config) {
        Ok(request) => request,
        Err(error) => {
            // `CouldNotSendNotification` has the code 0, which only `*` ignores.
            return if config.is_ignored_error_code(0) {
                Ok(())
            } else {
                Err(error.into())
            };
        }
    };

    let response = client::post(format!("{API}/Accounts/{account_sid}/{resource}.json"))
        .basic_auth(username, password)
        .form(params)
        .await?;
    if response.successful() {
        return Ok(());
    }
    let code = response
        .json::<Value>()
        .ok()
        .and_then(|body| body["code"].as_i64())
        .unwrap_or_default();
    if config.is_ignored_error_code(code) {
        return Ok(());
    }
    response.ensure_successful()?;
    Ok(())
}

/// Form parameters, in order, with repeated names allowed.
type Form = Vec<(String, String)>;

/// The resource and form parameters: `Twilio::sendSmsMessage` and `Twilio::makeCall`.
fn params(
    route: &TwilioRoute,
    message: &TwilioMessage,
    config: &TwilioConfig,
) -> Result<(&'static str, Form), CouldNotSendNotification> {
    match message {
        TwilioMessage::Sms(message) => sms_params(route, &message.sms, None, config).map(|params| ("Messages", params)),
        TwilioMessage::Mms(message) => {
            sms_params(route, &message.sms, message.media_url.as_deref(), config).map(|params| ("Messages", params))
        }
        TwilioMessage::Call(message) => call_params(route, message, config).map(|params| ("Calls", params)),
    }
}

fn sms_params(
    route: &TwilioRoute,
    sms: &SmsFields,
    media_url: Option<&str>,
    config: &TwilioConfig,
) -> Result<Vec<(String, String)>, CouldNotSendNotification> {
    let mut sms = sms.clone();
    if route.alphanumeric_sender
        && let Some(sender) = config
            .alphanumeric_sender
            .as_deref()
            .filter(|sender| !sender.is_empty())
    {
        sms.from = Some(sender.to_owned());
    }

    let to = config
        .debug_to
        .clone()
        .filter(|debug_to| !debug_to.is_empty())
        .unwrap_or_else(|| route.to.clone());
    let mut params = vec![
        ("To".to_owned(), to),
        ("Body".to_owned(), sms.content.trim().to_owned()),
    ];
    let mut put = |name: &str, value: Option<String>| {
        if let Some(value) = value.filter(|value| !value.is_empty()) {
            params.push((name.to_owned(), value));
        }
    };

    let messaging_service_sid = sms
        .messaging_service_sid
        .clone()
        .filter(|sid| !sid.is_empty())
        .or_else(|| config.sms_service_sid.clone().filter(|sid| !sid.is_empty()));
    put("MessagingServiceSid", messaging_service_sid.clone());
    if config.shorten_urls {
        put("ShortenUrls", Some("true".to_owned()));
    }
    let from = sms
        .get_from()
        .map(str::to_owned)
        .or_else(|| config.from.clone().filter(|from| !from.is_empty()));
    put("From", from.clone());
    if from.is_none() && messaging_service_sid.is_none() {
        return Err(CouldNotSendNotification::MissingFrom);
    }

    // `fillOptionalParams` sends only truthy values.
    let flag = |value: Option<bool>| value.filter(|value| *value).map(|_| "true".to_owned());
    let number = |value: Option<u32>| value.filter(|value| *value != 0).map(|value| value.to_string());
    put("StatusCallback", sms.status_callback.clone());
    put("ApplicationSid", sms.application_sid.clone());
    put("ForceDelivery", flag(sms.force_delivery));
    put(
        "MaxPrice",
        sms.max_price
            .filter(|price| *price != 0.0)
            .map(|price| price.to_string()),
    );
    put("ProvideFeedback", flag(sms.provide_feedback));
    put("ValidityPeriod", number(sms.validity_period));
    put("Attempt", number(sms.attempt));
    put("ContentRetention", sms.content_retention.clone());
    put("AddressRetention", sms.address_retention.clone());
    put("SmartEncoded", flag(sms.smart_encoded));
    for action in &sms.persistent_action {
        put("PersistentAction", Some(action.clone()));
    }
    put("ScheduleType", sms.schedule_type.clone());
    put("SendAt", sms.send_at.clone());
    put("SendAsMms", flag(sms.send_as_mms));
    put("RiskCheck", sms.risk_check.clone());
    put("MediaUrl", media_url.map(str::to_owned));
    Ok(params)
}

fn call_params(
    route: &TwilioRoute,
    call: &TwilioCallMessage,
    config: &TwilioConfig,
) -> Result<Vec<(String, String)>, CouldNotSendNotification> {
    let to = config.debug_to.clone().unwrap_or_else(|| route.to.clone());
    let from = call
        .get_from()
        .map(str::to_owned)
        .or_else(|| config.from.clone().filter(|from| !from.is_empty()))
        .ok_or(CouldNotSendNotification::MissingFrom)?;
    let mut params = vec![
        ("To".to_owned(), to),
        ("From".to_owned(), from),
        ("Url".to_owned(), call.content.trim().to_owned()),
    ];
    let mut put = |name: &str, value: &Option<String>| {
        if let Some(value) = value.as_ref().filter(|value| !value.is_empty()) {
            params.push((name.to_owned(), value.clone()));
        }
    };
    put("StatusCallback", &call.status_callback);
    put("StatusCallbackMethod", &call.status_callback_method);
    put("Method", &call.method);
    put("FallbackUrl", &call.fallback_url);
    put("FallbackMethod", &call.fallback_method);
    Ok(params)
}
