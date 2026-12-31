//! The devices where someone is signed in. Laravel's `logout_other_devices` can't do this: it requires a password.

use laravel::db::{self, Builder, col};
use laravel::str;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::User;

/// A browser where someone used Omnia recently.
#[derive(Debug, Serialize)]
pub struct Device {
    /// Like "Firefox · Windows". Missing when the browser isn't a known one.
    pub name: Option<String>,
    pub last_activity: Timestamp,
    pub current: bool,
}

/// The devices of an account, the current one first.
pub async fn devices(user: &User, current: &str) -> laravel::Result<Vec<Device>> {
    let oldest = laravel::now().timestamp() - *laravel::config().session.lifetime;
    let sessions: Vec<(String, Option<String>, Timestamp)> = of(user.id)?
        .filter(col("last_activity").ge(oldest))
        .order_by(col("last_activity").desc())
        .select(["id", "user_agent", "last_activity"])
        .get()
        .await?;

    let mut devices: Vec<_> = sessions
        .into_iter()
        .map(|(id, user_agent, last_activity)| Device {
            name: user_agent.as_deref().and_then(device_name),
            last_activity,
            current: id == current,
        })
        .collect();
    devices.sort_by_key(|device| !device.current);

    Ok(devices)
}

/// Sign an account out of every device but the current one, which needs a new "Stay signed in" cookie: return the
/// account with its new token.
pub async fn end_others(user: &User, current: &str) -> laravel::Result<User> {
    db::connection("postgres")?
        .transaction(async |_| {
            forget_devices(user.id).await?;
            of(user.id)?.filter(col("id").ne(current)).delete().await?;

            User::find_or_fail(user.id).await
        })
        .await
}

/// Sign an account out everywhere.
pub async fn end_all(user_id: u64) -> laravel::Result<()> {
    forget_devices(user_id).await?;

    of(user_id)?.delete().await.map(drop)
}

/// Make the "Stay signed in" cookies useless.
async fn forget_devices(user_id: u64) -> laravel::Result<()> {
    db::connection("postgres")?
        .table("users")
        .filter(col("id").eq(user_id))
        .update(db::values! { remember_token: str::random(60) })
        .await
        .map(drop)
}

fn of(user_id: u64) -> laravel::Result<Builder> {
    Ok(db::connection("postgres")?
        .table("sessions")
        .filter(col("user_id").eq(user_id)))
}

/// The first match wins: most browsers also name the ones they imitate.
fn device_name(user_agent: &str) -> Option<String> {
    const BROWSERS: [(&str, &str); 7] = [
        ("Edg", "Edge"),
        ("OPR/", "Opera"),
        ("SamsungBrowser/", "Samsung Internet"),
        ("Firefox/", "Firefox"),
        ("FxiOS/", "Firefox"),
        ("Chrome/", "Chrome"),
        ("CriOS/", "Chrome"),
    ];
    const SYSTEMS: [(&str, &str); 7] = [
        ("Windows", "Windows"),
        ("Android", "Android"),
        ("iPhone", "iPhone"),
        ("iPad", "iPad"),
        ("Macintosh", "Mac"),
        ("CrOS", "ChromeOS"),
        ("Linux", "Linux"),
    ];
    let known = |names: &[(&str, &'static str)]| {
        names
            .iter()
            .find(|(mark, _)| user_agent.contains(mark))
            .map(|(_, name)| *name)
    };

    let browser = known(&BROWSERS).or_else(|| user_agent.contains("Safari/").then_some("Safari"));
    let names: Vec<_> = browser.into_iter().chain(known(&SYSTEMS)).collect();

    (!names.is_empty()).then(|| names.join(" · "))
}

#[cfg(test)]
mod tests {
    use super::device_name;

    #[test]
    fn a_device_has_the_name_of_its_browser_and_system() {
        let edge = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36 Edg/140.0.0.0";
        let safari = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Mobile/15E148 Safari/604.1";
        let chrome = "Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Mobile Safari/537.36";

        assert_eq!(device_name(edge).as_deref(), Some("Edge · Windows"));
        assert_eq!(device_name(safari).as_deref(), Some("Safari · iPhone"));
        assert_eq!(device_name(chrome).as_deref(), Some("Chrome · Android"));
        assert_eq!(device_name("curl/8.0"), None);
    }
}
