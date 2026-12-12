use clap::ValueEnum;

#[derive(Debug, Clone, Copy, ValueEnum, Eq, PartialEq)]
pub enum Toggle {
    Enable,
    Disable,
}
