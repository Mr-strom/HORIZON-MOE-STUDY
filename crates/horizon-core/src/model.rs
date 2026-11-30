use crate::domain::*;
use std::{fs::File, io::Read, path::Path};

/// Bounded inspection: only a 24-byte GGUF header, never tensors or metadata strings.
pub fn inspect_model(path: &str) -> Result<ModelRecord> {
    let input = Path::new(path);
    if path.len() > 4096
        || path.starts_with("\\\\")
        || path.starts_with("//")
        || !input.is_absolute()
    {
        return Err(invalid(
            "Choose an absolute path on a local drive. Network/device paths are not accepted.",
        ));
    }
    #[cfg(windows)]
    {
        let bytes = path.as_bytes();
        if bytes.len() < 3
            || !bytes[0].is_ascii_alphabetic()
            || bytes[1] != b':'
            || path[2..].contains(':')
        {
            return Err(invalid(
                "Use a local drive path without alternate data streams.",
            ));
        }
        use std::os::windows::fs::MetadataExt;
        #[link(name = "kernel32")]
        extern "system" {
            fn GetDriveTypeW(root: *const u16) -> u32;
        }
        let root = [bytes[0] as u16, b':' as u16, b'\\' as u16, 0];
        // Reject mapped network drives before touching the selected file.
        if ![2, 3].contains(&unsafe { GetDriveTypeW(root.as_ptr()) }) {
            return Err(invalid(
                "Select a file on a local fixed or removable drive.",
            ));
        }
        if input
            .components()
            .any(|part| part == std::path::Component::ParentDir)
        {
            return Err(invalid(
                "Choose a direct file path without parent-directory components.",
            ));
        }
        let mut ancestors: Vec<_> = input.ancestors().collect();
        ancestors.reverse();
        for ancestor in ancestors {
            if let Ok(metadata) = std::fs::symlink_metadata(ancestor) {
                if metadata.file_attributes() & 0x400 != 0 {
                    return Err(invalid("Reparse points, junctions and symbolic links are not supported for model import."));
                }
            }
        }
    }
    if !input
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("gguf"))
    {
        return Err(invalid("Only .gguf model files can be registered."));
    }
    let metadata = std::fs::symlink_metadata(input)
        .map_err(|_| invalid("File does not exist or cannot be accessed."))?;
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        return Err(invalid(
            "Select a regular local file, not a directory or symbolic link.",
        ));
    }
    let canonical = input
        .canonicalize()
        .map_err(|_| invalid("Cannot resolve model path."))?;
    #[cfg(windows)]
    if canonical.to_string_lossy().starts_with("\\\\?\\UNC\\") {
        return Err(invalid("Network model paths are not supported."));
    }
    let mut file =
        File::open(&canonical).map_err(|_| invalid("Model cannot be opened read-only."))?;
    let bytes = file
        .metadata()
        .map_err(|_| invalid("Cannot inspect file metadata."))?
        .len();
    let mut header = [0; 24];
    let complete = file.read_exact(&mut header).is_ok();
    let version = if complete && &header[..4] == b"GGUF" {
        Some(u32::from_le_bytes(header[4..8].try_into().unwrap()))
    } else {
        None
    };
    let sane = complete
        && version.is_some_and(|v| [2, 3].contains(&v))
        && u64::from_le_bytes(header[8..16].try_into().unwrap()) > 0;
    let mut record = ModelRecord::demo();
    record.id = id();
    record.name = input
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into();
    record.path = Some(path.into());
    record.bytes = Some(bytes);
    record.format = "GGUF".into();
    record.version = version;
    record.compatibility = if sane { "Unknown" } else { "Incompatible" }.into();
    record.reason = if sane { "GGUF v2/v3 header found. Architecture, tokenizer, tensors, license, checksum and CPU runtime compatibility are unverified. Nothing loaded." }
        else { "Invalid/truncated GGUF header, unsupported version, or no tensors. Nothing loaded." }.into();
    record.backend_requirements = "Verified CPU-only llama.cpp adapter (not implemented)".into();
    Ok(record)
}
