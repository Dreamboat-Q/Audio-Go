#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OutputVolumeState {
    pub level: f32,
    pub muted: bool,
}

pub trait OutputVolumeStateReader: Send + Sync + 'static {
    fn read_state(&self) -> Option<OutputVolumeState>;
}

#[cfg(feature = "dynamic-dispatch")]
impl OutputVolumeStateReader for Box<dyn OutputVolumeStateReader> {
    fn read_state(&self) -> Option<OutputVolumeState> {
        (**self).read_state()
    }
}

pub trait OutputVolumeReader: Send + Sync + 'static {
    fn read(&self) -> Option<f32>;
}

#[cfg(feature = "dynamic-dispatch")]
impl OutputVolumeReader for Box<dyn OutputVolumeReader> {
    fn read(&self) -> Option<f32> {
        (**self).read()
    }
}
