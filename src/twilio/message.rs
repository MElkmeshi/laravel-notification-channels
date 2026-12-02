//! `TwilioMessage`, `TwilioSmsMessage`, `TwilioMmsMessage`, and `TwilioCallMessage`.

use serde::{Deserialize, Serialize};

/// Any message the [`Twilio`](crate::twilio::Twilio) channel sends: PHP's abstract
/// `TwilioMessage`. A `#[via(Twilio)]` method may return a [`TwilioSmsMessage`],
/// [`TwilioMmsMessage`], [`TwilioCallMessage`], or a string for a text message.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TwilioMessage {
    /// A text message.
    Sms(TwilioSmsMessage),
    /// A picture message.
    Mms(TwilioMmsMessage),
    /// A voice call.
    Call(TwilioCallMessage),
}

impl From<TwilioSmsMessage> for TwilioMessage {
    fn from(message: TwilioSmsMessage) -> Self {
        Self::Sms(message)
    }
}

impl From<TwilioMmsMessage> for TwilioMessage {
    fn from(message: TwilioMmsMessage) -> Self {
        Self::Mms(message)
    }
}

impl From<TwilioCallMessage> for TwilioMessage {
    fn from(message: TwilioCallMessage) -> Self {
        Self::Call(message)
    }
}

impl From<&str> for TwilioMessage {
    fn from(content: &str) -> Self {
        Self::Sms(TwilioSmsMessage::create(content))
    }
}

impl From<String> for TwilioMessage {
    fn from(content: String) -> Self {
        Self::Sms(TwilioSmsMessage::create(content))
    }
}

/// The fields of `TwilioMessage` and `TwilioSmsMessage`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct SmsFields {
    pub(crate) content: String,
    pub(crate) from: Option<String>,
    pub(crate) status_callback: Option<String>,
    pub(crate) status_callback_method: Option<String>,
    pub(crate) alpha_num_sender: Option<String>,
    pub(crate) messaging_service_sid: Option<String>,
    pub(crate) application_sid: Option<String>,
    pub(crate) force_delivery: Option<bool>,
    pub(crate) max_price: Option<f64>,
    pub(crate) provide_feedback: Option<bool>,
    pub(crate) validity_period: Option<u32>,
    pub(crate) attempt: Option<u32>,
    pub(crate) content_retention: Option<String>,
    pub(crate) address_retention: Option<String>,
    pub(crate) smart_encoded: Option<bool>,
    pub(crate) persistent_action: Vec<String>,
    pub(crate) schedule_type: Option<String>,
    pub(crate) send_at: Option<String>,
    pub(crate) send_as_mms: Option<bool>,
    pub(crate) risk_check: Option<String>,
}

impl SmsFields {
    /// `TwilioSmsMessage::getFrom`: the sender number, else the alphanumeric sender.
    pub(crate) fn get_from(&self) -> Option<&str> {
        self.from
            .as_deref()
            .filter(|from| !from.is_empty())
            .or_else(|| self.alpha_num_sender.as_deref().filter(|sender| !sender.is_empty()))
    }
}

macro_rules! sms_methods {
    () => {
        /// The message's text: `content`.
        #[must_use]
        pub fn content(mut self, content: impl Into<String>) -> Self {
            self.sms.content = content.into();
            self
        }

        /// The sender number: `from`.
        #[must_use]
        pub fn from(mut self, from: impl Into<String>) -> Self {
            self.sms.from = Some(from.into());
            self
        }

        /// The sender: the `from` number, else the alphanumeric sender: `getFrom`.
        #[must_use]
        pub fn get_from(&self) -> Option<&str> {
            self.sms.get_from()
        }

        /// The URL Twilio posts status updates to: `statusCallback`.
        #[must_use]
        pub fn status_callback(mut self, url: impl Into<String>) -> Self {
            self.sms.status_callback = Some(url.into());
            self
        }

        /// The HTTP method of the status callback: `statusCallbackMethod`. Twilio's message API
        /// has no such parameter, so, as with PHP's SDK, it isn't sent for text messages.
        #[must_use]
        pub fn status_callback_method(mut self, method: impl Into<String>) -> Self {
            self.sms.status_callback_method = Some(method.into());
            self
        }

        /// The Messaging Service SID: `messagingServiceSid`.
        #[must_use]
        pub fn messaging_service_sid(mut self, sid: impl Into<String>) -> Self {
            self.sms.messaging_service_sid = Some(sid.into());
            self
        }

        /// The message's Messaging Service SID: `getMessagingServiceSid`.
        #[must_use]
        pub fn get_messaging_service_sid(&self) -> Option<&str> {
            self.sms.messaging_service_sid.as_deref()
        }

        /// An alphanumeric sender ID for this message: `sender`.
        #[must_use]
        pub fn sender(mut self, sender: impl Into<String>) -> Self {
            self.sms.alpha_num_sender = Some(sender.into());
            self
        }

        /// `applicationSid`.
        #[must_use]
        pub fn application_sid(mut self, sid: impl Into<String>) -> Self {
            self.sms.application_sid = Some(sid.into());
            self
        }

        /// `forceDelivery`.
        #[must_use]
        pub fn force_delivery(mut self, force: bool) -> Self {
            self.sms.force_delivery = Some(force);
            self
        }

        /// The highest price, in the account's currency, to pay for the message: `maxPrice`.
        #[must_use]
        pub fn max_price(mut self, price: f64) -> Self {
            self.sms.max_price = Some(price);
            self
        }

        /// `provideFeedback`.
        #[must_use]
        pub fn provide_feedback(mut self, provide: bool) -> Self {
            self.sms.provide_feedback = Some(provide);
            self
        }

        /// How many seconds the message may wait in the queue: `validityPeriod`.
        #[must_use]
        pub fn validity_period(mut self, seconds: u32) -> Self {
            self.sms.validity_period = Some(seconds);
            self
        }

        /// `attempt`.
        #[must_use]
        pub fn attempt(mut self, attempt: u32) -> Self {
            self.sms.attempt = Some(attempt);
            self
        }

        /// `contentRetention`.
        #[must_use]
        pub fn content_retention(mut self, retention: impl Into<String>) -> Self {
            self.sms.content_retention = Some(retention.into());
            self
        }

        /// `addressRetention`.
        #[must_use]
        pub fn address_retention(mut self, retention: impl Into<String>) -> Self {
            self.sms.address_retention = Some(retention.into());
            self
        }

        /// `smartEncoded`.
        #[must_use]
        pub fn smart_encoded(mut self, smart: bool) -> Self {
            self.sms.smart_encoded = Some(smart);
            self
        }

        /// `persistentAction`.
        #[must_use]
        pub fn persistent_action(mut self, actions: impl IntoIterator<Item = impl Into<String>>) -> Self {
            self.sms.persistent_action = actions.into_iter().map(Into::into).collect();
            self
        }

        /// `scheduleType`, such as `fixed`.
        #[must_use]
        pub fn schedule_type(mut self, schedule_type: impl Into<String>) -> Self {
            self.sms.schedule_type = Some(schedule_type.into());
            self
        }

        /// When to send a scheduled message, in ISO 8601: `sendAt`.
        #[must_use]
        pub fn send_at(mut self, send_at: impl Into<String>) -> Self {
            self.sms.send_at = Some(send_at.into());
            self
        }

        /// `sendAsMms`.
        #[must_use]
        pub fn send_as_mms(mut self, send_as_mms: bool) -> Self {
            self.sms.send_as_mms = Some(send_as_mms);
            self
        }

        /// `riskCheck`.
        #[must_use]
        pub fn risk_check(mut self, risk_check: impl Into<String>) -> Self {
            self.sms.risk_check = Some(risk_check.into());
            self
        }
    };
}

/// A text message: the PHP package's `TwilioSmsMessage`.
///
/// ```
/// use laravel_notification_channels::twilio::TwilioSmsMessage;
///
/// let message = TwilioSmsMessage::create("Your account was approved!").from("+15555550123");
/// ```
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TwilioSmsMessage {
    pub(crate) sms: SmsFields,
}

impl TwilioSmsMessage {
    /// A message with this text: `create`.
    #[must_use]
    pub fn create(content: impl Into<String>) -> Self {
        Self::default().content(content)
    }

    sms_methods!();
}

/// A picture message: the PHP package's `TwilioMmsMessage`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TwilioMmsMessage {
    pub(crate) sms: SmsFields,
    pub(crate) media_url: Option<String>,
}

impl TwilioMmsMessage {
    /// A message with this text: `create`.
    #[must_use]
    pub fn create(content: impl Into<String>) -> Self {
        Self::default().content(content)
    }

    /// The picture's URL: `mediaUrl`.
    #[must_use]
    pub fn media_url(mut self, url: impl Into<String>) -> Self {
        self.media_url = Some(url.into());
        self
    }

    sms_methods!();
}

/// A voice call that plays the TwiML at a URL: the PHP package's `TwilioCallMessage`.
///
/// ```
/// use laravel_notification_channels::twilio::TwilioCallMessage;
///
/// let call = TwilioCallMessage::create("https://example.com/twiml/approved.xml");
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TwilioCallMessage {
    pub(crate) content: String,
    pub(crate) from: Option<String>,
    pub(crate) status_callback: Option<String>,
    pub(crate) status_callback_method: Option<String>,
    pub(crate) method: Option<String>,
    pub(crate) status: Option<String>,
    pub(crate) fallback_url: Option<String>,
    pub(crate) fallback_method: Option<String>,
}

impl TwilioCallMessage {
    /// `STATUS_CANCELED`.
    pub const STATUS_CANCELED: &'static str = "canceled";
    /// `STATUS_COMPLETED`.
    pub const STATUS_COMPLETED: &'static str = "completed";

    /// A call to the TwiML at this URL: `create`.
    #[must_use]
    pub fn create(url: impl Into<String>) -> Self {
        Self::default().url(url)
    }

    /// The TwiML URL: `url` (or `content`).
    #[must_use]
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.content = url.into();
        self
    }

    /// The caller number: `from`.
    #[must_use]
    pub fn from(mut self, from: impl Into<String>) -> Self {
        self.from = Some(from.into());
        self
    }

    /// The caller number: `getFrom`.
    #[must_use]
    pub fn get_from(&self) -> Option<&str> {
        self.from.as_deref().filter(|from| !from.is_empty())
    }

    /// `statusCallback`.
    #[must_use]
    pub fn status_callback(mut self, url: impl Into<String>) -> Self {
        self.status_callback = Some(url.into());
        self
    }

    /// `statusCallbackMethod`.
    #[must_use]
    pub fn status_callback_method(mut self, method: impl Into<String>) -> Self {
        self.status_callback_method = Some(method.into());
        self
    }

    /// The HTTP method Twilio fetches the TwiML with: `method`.
    #[must_use]
    pub fn method(mut self, method: impl Into<String>) -> Self {
        self.method = Some(method.into());
        self
    }

    /// `status`. Twilio's call API has no such parameter when creating a call, so, as with PHP's
    /// SDK, it isn't sent.
    #[must_use]
    pub fn status(mut self, status: impl Into<String>) -> Self {
        self.status = Some(status.into());
        self
    }

    /// `fallbackUrl`.
    #[must_use]
    pub fn fallback_url(mut self, url: impl Into<String>) -> Self {
        self.fallback_url = Some(url.into());
        self
    }

    /// `fallbackMethod`.
    #[must_use]
    pub fn fallback_method(mut self, method: impl Into<String>) -> Self {
        self.fallback_method = Some(method.into());
        self
    }
}
