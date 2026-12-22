//! The script that signs the administrator in to the server (`cli/ssh.feature`).
//!
//! It decides who signs in and where, and nothing more: the signing in itself is the world's it
//! is handed, so nothing here reaches another computer.

use async_trait::async_trait;

/// What the script is given of the world it runs in.
#[async_trait]
pub trait SshWorld: Send + Sync {
    /// Signs in and stays until the session ends, giving the status it ended with.
    async fn sign_in(&self, account: &str, host: &str) -> i32;

    /// Says a line to whoever ran the script.
    fn say(&self, line: &str);
}

/// The account the Deploy workflow signs in as, and the one the administrator uses on the server
/// (server-setup.md).
pub const ACCOUNT: &str = "deploy";

/// The script's work, with the server's address (`DEPLOY_SSH_HOST`) as the setting gives it. It
/// answers with the session's own status, so that whatever ran it can tell how the session ended.
pub async fn run_ssh(host: Option<&str>, world: &dyn SshWorld) -> i32 {
    let Some(host) = host.map(str::trim).filter(|host| !host.is_empty()) else {
        world.say("The server's address is needed: set DEPLOY_SSH_HOST (see .env.example).");
        return 1;
    };
    world.sign_in(ACCOUNT, host).await
}
