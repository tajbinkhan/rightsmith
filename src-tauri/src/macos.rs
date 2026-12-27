//! App icons and file types, from AppKit.

use base64::{engine::general_purpose::STANDARD, Engine};
use objc2::{rc::autoreleasepool, AnyThread};
use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSWorkspace};
use objc2_foundation::{NSDictionary, NSPoint, NSRect, NSSize, NSString};
use objc2_uniform_type_identifiers::UTType;

use crate::config::MenuItem;

/// The app's icon as a PNG data URL.
pub fn icon_data_url(path: &str, size: f64) -> Option<String> {
    autoreleasepool(|_| {
        let image = NSWorkspace::sharedWorkspace().iconForFile(&NSString::from_str(path));
        let mut rect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(size, size));
        let picture = unsafe { image.CGImageForProposedRect_context_hints(&mut rect, None, None) }?;
        let bitmap = NSBitmapImageRep::initWithCGImage(NSBitmapImageRep::alloc(), &picture);
        let png = unsafe {
            bitmap.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
        }?;
        Some(format!("data:image/png;base64,{}", STANDARD.encode(png.to_vec())))
    })
}

/// Whether the item's app says it opens files with this extension.
/// `FinderSync.swift` makes the same decision for real files.
pub fn opens_extension(item: &MenuItem, extension: &str) -> bool {
    let extension = extension.to_lowercase();
    if item.extensions.contains(&extension) {
        return true;
    }
    autoreleasepool(|_| {
        let Some(file_type) = UTType::typeWithFilenameExtension(&NSString::from_str(&extension)) else {
            return false;
        };
        item.types.iter().any(|id| {
            UTType::typeWithIdentifier(&NSString::from_str(id))
                .is_some_and(|declared| file_type.conformsToType(&declared))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Action, MenuItem};

    #[test]
    fn matches_files_by_type_and_extension() {
        let mut item = MenuItem::for_action(Action::CopyPath).unwrap();
        item.types = vec!["public.image".into(), "not.a.real.type".into()];
        item.extensions = vec!["zzz".into()];
        assert!(opens_extension(&item, "png"));
        assert!(opens_extension(&item, "ZZZ"));
        assert!(!opens_extension(&item, "pdf"));
    }

    #[test]
    fn reads_a_real_icon() {
        let url = icon_data_url("/System/Applications/Utilities/Terminal.app", 64.0).unwrap();
        assert!(url.starts_with("data:image/png;base64,") && url.len() > 1000);
    }
}
