use crate::{
    config::finger_to_column::FingerToColumn,
    config::info::Info,
};
use serde::Deserialize;

#[derive(Deserialize, Clone, Default)]
pub struct Config
{
    pub info: Info,
    pub finger_to_column: FingerToColumn,
}

#[test]
fn test()
{
    Config::default();
}
