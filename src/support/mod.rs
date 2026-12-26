pub const VERSION: &str = match option_env!("APP_VERSION") {
    Some(value) if !value.is_empty() => value,
    _ => env!("CARGO_PKG_VERSION"),
};

pub const COMMIT_ID: &str = match option_env!("APP_COMMIT_ID") {
    Some(value) => value,
    None => "N/A",
};
pub const BUILD_EPOCH: &str = match option_env!("APP_BUILD_EPOCH") {
    Some(value) => value,
    None => "",
};
pub const OFFICIAL_SITE: &str = match option_env!("APP_SITE") {
    Some(value) => value,
    None => "",
};
