//! The mark of Velvet, as it comes with the program: the same picture everywhere it is shown.
use std::cell::RefCell;
use std::rc::Rc;
use velvet_compose::Bitmap;

const ICON: &[u8] = include_bytes!("../res/velvet.ico");

thread_local! {
    static PICTURE: RefCell<Option<Option<Rc<Bitmap>>>> = const { RefCell::new(None) };
}

/// The icon, decoded once for this thread.
pub fn bitmap() -> Option<Rc<Bitmap>> {
    PICTURE.with(|slot| {
        if let Some(b) = &*slot.borrow() {
            return b.clone();
        }
        let made = decode();
        *slot.borrow_mut() = Some(made.clone());
        made
    })
}

fn decode() -> Option<Rc<Bitmap>> {
    // WIC is a COM server; a thread that draws has usually set COM up already.
    let _ = unsafe { windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_APARTMENTTHREADED) };
    let p = velvet_platform::image::decode(ICON, 256).ok()?;
    Some(Bitmap::new(p.w, p.h, p.bgra))
}
