//! `VapidKeysGenerateCommand`: `webpush:vapid`.

use laravel::console::{Console, clap};

use super::config::WebPushConfig;
use super::vapid::{VapidKeys, create_vapid_keys};

/// Generate VAPID keys.
#[derive(clap::Parser)]
#[command(name = "webpush:vapid")]
pub(crate) struct VapidKeysGenerate {
    /// Display the keys instead of modifying files.
    #[arg(long)]
    show: bool,
    /// Force the operation to run when in production.
    #[arg(long)]
    force: bool,
}

#[laravel::console::command]
impl VapidKeysGenerate {
    async fn handle(self, console: &mut Console) -> laravel::Result<()> {
        let keys = create_vapid_keys();

        if self.show {
            console.line(format!("VAPID_PUBLIC_KEY={}", keys.public_key));
            console.line(format!("VAPID_PRIVATE_KEY={}", keys.private_key));
            return Ok(());
        }

        let config = laravel::config();
        let has_keys = config
            .section::<WebPushConfig>()
            .vapid_public_key
            .as_deref()
            .is_some_and(|key| !key.is_empty());
        // `ConfirmableTrait::confirmToProceed`: asks only in production, unless `--force`.
        if has_keys
            && config.app.env.is_production()
            && !self.force
            && !console
                .confirm("Application in production. Are you sure you want to run this command?")
                .default(false)
                .await?
        {
            console.warn("Command cancelled.");
            return Ok(());
        }

        let path = config.app.base_path.join(".env");
        let contents = std::fs::read_to_string(&path)
            .map_err(|error| laravel::Error::msg(format!("Unable to read the environment file: {error}")))?;
        std::fs::write(&path, with_keys(&contents, &keys))
            .map_err(|error| laravel::Error::msg(format!("Unable to write the environment file: {error}")))?;

        console.info("VAPID keys set successfully.");
        Ok(())
    }
}

/// The environment file with the keys set: `writeNewEnvironmentFileWith`.
pub(crate) fn with_keys(contents: &str, keys: &VapidKeys) -> String {
    let mut contents = contents.to_owned();
    for name in ["VAPID_PUBLIC_KEY", "VAPID_PRIVATE_KEY"] {
        if !contents.contains(name) {
            contents.push('\n');
            contents.push_str(name);
            contents.push('=');
        }
    }
    let prefix_public = "VAPID_PUBLIC_KEY=";
    let prefix_private = "VAPID_PRIVATE_KEY=";
    contents
        .split('\n')
        .map(|line| {
            if line.starts_with(prefix_public) {
                format!("{prefix_public}{}", keys.public_key)
            } else if line.starts_with(prefix_private) {
                format!("{prefix_private}{}", keys.private_key)
            } else {
                line.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys() -> VapidKeys {
        VapidKeys {
            public_key: "public".to_owned(),
            private_key: "private".to_owned(),
        }
    }

    #[test]
    fn appends_missing_keys() {
        assert_eq!(
            with_keys("APP_NAME=Laravel", &keys()),
            "APP_NAME=Laravel\nVAPID_PUBLIC_KEY=public\nVAPID_PRIVATE_KEY=private"
        );
    }

    #[test]
    fn replaces_existing_keys() {
        assert_eq!(
            with_keys(
                "VAPID_PUBLIC_KEY=old\nAPP_NAME=Laravel\nVAPID_PRIVATE_KEY=older\n",
                &keys()
            ),
            "VAPID_PUBLIC_KEY=public\nAPP_NAME=Laravel\nVAPID_PRIVATE_KEY=private\n"
        );
    }
}
