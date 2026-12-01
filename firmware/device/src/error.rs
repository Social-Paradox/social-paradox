use std::fmt::Debug;

pub trait DebugContext<T> {
    fn debug_context(self, operation: &'static str) -> anyhow::Result<T>;
}

impl<T, E: Debug> DebugContext<T> for Result<T, E> {
    fn debug_context(self, operation: &'static str) -> anyhow::Result<T> {
        self.map_err(|error| anyhow::anyhow!("{operation}: {error:?}"))
    }
}
