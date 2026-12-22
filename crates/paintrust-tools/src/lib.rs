//! Ferramentas. Spec: docs/specs/tools.md
use paintrust_core::Command;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointerEvent {
    pub x: f32,
    pub y: f32,
    pub pressure: f32,
}

pub trait Tool {
    fn id(&self) -> &'static str;
    fn press(&mut self, event: PointerEvent);
    fn drag(&mut self, event: PointerEvent);
    fn release(&mut self, event: PointerEvent) -> Option<Box<dyn Command>>;
}
