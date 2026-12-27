use std::error::Error;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

/// Stable categories for failures that cross the local server/package boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ServerBoundaryErrorKind {
    PackageResolution,
    PackageValidation,
    ProcessSpawn,
    ProcessReadiness,
}

impl ServerBoundaryErrorKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::PackageResolution => "package-resolution",
            Self::PackageValidation => "package-validation",
            Self::ProcessSpawn => "process-spawn",
            Self::ProcessReadiness => "process-readiness",
        }
    }

    fn user_message(self) -> &'static str {
        match self {
            Self::PackageResolution | Self::PackageValidation => {
                "VS Code sunucu paketi doğrulanamadı. Ayrıntılar için uygulama günlüklerini kontrol edin."
            }
            Self::ProcessSpawn | Self::ProcessReadiness => {
                "VS Code sunucusu başlatılamadı. Ayrıntılar için uygulama günlüklerini kontrol edin."
            }
        }
    }
}

/// Adds domain context while retaining the original operating-system or parser error.
#[derive(Debug)]
pub(crate) struct ServerBoundaryError {
    kind: ServerBoundaryErrorKind,
    operation: &'static str,
    resource: Option<PathBuf>,
    source: Box<dyn Error + Send + Sync>,
}

impl ServerBoundaryError {
    pub(crate) fn from_io(
        kind: ServerBoundaryErrorKind,
        operation: &'static str,
        resource: Option<&Path>,
        source: io::Error,
    ) -> Self {
        Self::new(kind, operation, resource, source)
    }

    pub(crate) fn new<E>(
        kind: ServerBoundaryErrorKind,
        operation: &'static str,
        resource: Option<&Path>,
        source: E,
    ) -> Self
    where
        E: Error + Send + Sync + 'static,
    {
        Self {
            kind,
            operation,
            resource: resource.map(Path::to_path_buf),
            source: Box::new(source),
        }
    }

    pub(crate) fn user_message(&self) -> &'static str {
        self.kind.user_message()
    }

    /// Emit one stable, machine-searchable diagnostic without logging tokens or payloads.
    pub(crate) fn report(&self) {
        eprintln!(
            "[Code - OSS Tauri][boundary] kind={} operation={} resource={:?} cause={}",
            self.kind.as_str(),
            self.operation,
            self.resource,
            self.source
        );
    }
}

impl fmt::Display for ServerBoundaryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{} failed during {}",
            self.kind.as_str(),
            self.operation
        )?;
        if let Some(resource) = &self.resource {
            write!(formatter, " for {}", resource.display())?;
        }
        write!(formatter, ": {}", self.source)
    }
}

impl Error for ServerBoundaryError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.source.as_ref())
    }
}

#[cfg(test)]
mod tests {
    use super::{ServerBoundaryError, ServerBoundaryErrorKind};
    use std::error::Error;
    use std::io;
    use std::path::Path;

    #[test]
    fn typed_boundary_error_preserves_operation_resource_and_source() {
        let error = ServerBoundaryError::from_io(
            ServerBoundaryErrorKind::ProcessSpawn,
            "spawn_reh_process",
            Some(Path::new(
                "/Applications/Code Tauri/server/bin/code-server-oss",
            )),
            io::Error::new(io::ErrorKind::NotFound, "executable missing"),
        );

        assert_eq!(error.kind, ServerBoundaryErrorKind::ProcessSpawn);
        assert_eq!(error.operation, "spawn_reh_process");
        assert_eq!(
            error.resource.as_deref(),
            Some(Path::new(
                "/Applications/Code Tauri/server/bin/code-server-oss"
            ))
        );
        assert!(error.to_string().contains("process-spawn"));
        assert!(error.to_string().contains("spawn_reh_process"));
        assert!(error
            .source()
            .and_then(|source| source.downcast_ref::<io::Error>())
            .is_some());
    }

    #[test]
    fn user_message_does_not_expose_internal_paths_or_source_details() {
        let error = ServerBoundaryError::from_io(
            ServerBoundaryErrorKind::PackageValidation,
            "validate_server_bundle_directory",
            Some(Path::new("/private/build/server")),
            io::Error::new(io::ErrorKind::InvalidData, "private package detail"),
        );

        let message = error.user_message();
        assert!(message.contains("sunucu paketi"));
        assert!(!message.contains("/private/build"));
        assert!(!message.contains("private package detail"));
    }
}
