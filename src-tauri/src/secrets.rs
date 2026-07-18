use keyring::Entry;

const SERVICE: &str = "com.dezirl.job-autopilot";

pub fn set_secret(key: &str, value: &str) -> anyhow::Result<()> {
    let entry = Entry::new(SERVICE, key)?;
    entry.set_password(value)?;
    Ok(())
}

pub fn get_secret(key: &str) -> anyhow::Result<Option<String>> {
    let entry = Entry::new(SERVICE, key)?;
    match entry.get_password() {
        Ok(v) => Ok(Some(v)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

pub fn delete_secret(key: &str) -> anyhow::Result<()> {
    let entry = Entry::new(SERVICE, key)?;
    match entry.delete_credential() {
        Ok(_) => Ok(()),
        Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(e.into()),
    }
}

pub mod keys {
    pub const HH_CLIENT_ID: &str = "hh_client_id";
    pub const HH_CLIENT_SECRET: &str = "hh_client_secret";
    pub const HH_ACCESS_TOKEN: &str = "hh_access_token";
    pub const HH_REFRESH_TOKEN: &str = "hh_refresh_token";
    pub const HH_TOKEN_EXPIRES_AT: &str = "hh_token_expires_at";
    pub const AI_API_KEY: &str = "ai_api_key";
}
