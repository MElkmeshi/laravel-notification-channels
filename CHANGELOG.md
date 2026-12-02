# Changelog

All notable changes to this package are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/).

## Unreleased

## 0.1.0 — 2026-12-02

First release, with four channels behind Cargo features:

- `webpush` (laravel-notification-channels/webpush 13.0.1): the `push_subscriptions` table, `HasPushSubscriptions`, `WebPushMessage`, VAPID with `webpush:vapid`, `aes128gcm` encryption, expired subscriptions deleted on 404/410, and the sent/failed events.
- `telegram` (laravel-notification-channels/telegram 8.0.0): `TelegramMessage` with keyboards and chunking, `TelegramFile`, `TelegramLocation`, and the rate limit retry.
- `twilio` (laravel-notification-channels/twilio 4.2.0): text, picture, and call messages, both authentication modes, alphanumeric sender, Messaging Service, debug number, and ignored error codes.
- `fcm` (laravel-notification-channels/fcm 6.2.0): `FcmMessage`, `FcmNotification`, the token and topic channels, through `laravel-firebase`.
