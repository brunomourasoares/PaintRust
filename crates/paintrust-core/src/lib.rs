//! Núcleo sem interface, GPU, disco ou rede. Spec: docs/specs/core.md
//! Contratos provisórios: a tarefa A-01 os completa.

/// Documento em edição.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Document {
    pub width: u32,
    pub height: u32,
}

/// Alteração reversível do documento.
pub trait Command {
    fn name(&self) -> &str;
    fn apply(&mut self, document: &mut Document);
    fn revert(&mut self, document: &mut Document);
}

/// Processamento de pixels, em GPU ou CPU.
pub trait ComputeBackend {
    fn name(&self) -> &str;
}
