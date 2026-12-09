use std::cell::{Cell, RefCell};
use std::time::{Duration, SystemTime};

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, class, define_class, msg_send, sel};
use objc2_app_kit::{
    NSBitmapImageRep, NSBox, NSBoxType, NSButton, NSColor, NSControlStateValueOff,
    NSControlStateValueOn, NSFont, NSFontWeightMedium, NSImage, NSImageNameStatusAvailable,
    NSImageNameStatusNone, NSImageView, NSMenuItem, NSStatusItem, NSTextField, NSTitlePosition,
    NSView,
};
use objc2_foundation::{
    NSBundle, NSData, NSError, NSInteger, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString,
    NSTimer, ns_string,
};

use crate::power::Awake;

const AWAKE: [&[u8]; 2] = [
    include_bytes!("../assets/owl-awake.png"),
    include_bytes!("../assets/owl-awake@2x.png"),
];
const ASLEEP: [&[u8]; 2] = [
    include_bytes!("../assets/owl-asleep.png"),
    include_bytes!("../assets/owl-asleep@2x.png"),
];

const OFF: NSInteger = 0;
const FOREVER: NSInteger = -1;
const ROWS: [[NSInteger; COLS]; 2] = [[OFF, 1, 2, 4], [6, 8, 12, FOREVER]];
const COLS: usize = 4;
const TICK_SECS: f64 = 30.0;

const BTN_W: f64 = 44.0;
const BTN_H: f64 = 28.0;
const GAP: f64 = 6.0;
const RADIUS: f64 = 6.0;
const PAD_X: f64 = 14.0;
const PAD_Y: f64 = 6.0;
const WIDTH: f64 = 2.0 * PAD_X + COLS as f64 * BTN_W + (COLS - 1) as f64 * GAP;
const TITLE_H: f64 = 22.0;
const TITLE_TOP: f64 = 14.0;
const TITLE_BOTTOM: f64 = 10.0;

fn green() -> Retained<NSColor> {
    NSColor::colorWithSRGBRed_green_blue_alpha(83.0 / 255.0, 176.0 / 255.0, 54.0 / 255.0, 1.0)
}

pub struct Ivars {
    item: Retained<NSStatusItem>,
    awake: RefCell<Option<Awake>>,
    deadline: Cell<Option<SystemTime>>,
    choice: Cell<NSInteger>,
    buttons: RefCell<Vec<(Retained<NSBox>, Retained<NSButton>)>>,
    dot: RefCell<Option<Retained<NSImageView>>>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Ivars]
    pub struct Panel;

    unsafe impl NSObjectProtocol for Panel {}

    impl Panel {
        #[unsafe(method(choose:))]
        fn choose(&self, sender: &NSButton) {
            self.set(sender.tag());
            if let Some(menu) = sender.enclosingMenuItem().and_then(|i| unsafe { i.menu() }) {
                menu.cancelTracking();
            }
        }

        #[unsafe(method(tick:))]
        fn tick(&self, _timer: &NSTimer) {
            if self.ivars().deadline.get().is_some_and(|d| SystemTime::now() >= d) {
                self.set(OFF);
            }
        }

        #[unsafe(method(toggleLogin:))]
        fn toggle_login(&self, _item: &NSMenuItem) {
            let service = login_service();
            let result: Result<(), Retained<NSError>> = unsafe {
                if login_enabled(&service) {
                    msg_send![&service, unregisterAndReturnError: _]
                } else {
                    msg_send![&service, registerAndReturnError: _]
                }
            };
            if let Err(e) = result {
                eprintln!("Launch at Login falhou: {}", e.localizedDescription());
            }
        }

        #[unsafe(method(validateMenuItem:))]
        fn validate_menu_item(&self, item: &NSMenuItem) -> bool {
            let on = login_enabled(&login_service());
            item.setState(if on { NSControlStateValueOn } else { NSControlStateValueOff });
            NSBundle::mainBundle().bundleIdentifier().is_some()
        }
    }
);

impl Panel {
    pub fn new(item: Retained<NSStatusItem>, mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars {
            item,
            awake: RefCell::new(None),
            deadline: Cell::new(None),
            choice: Cell::new(OFF),
            buttons: RefCell::new(Vec::new()),
            dot: RefCell::new(None),
        });
        let this: Retained<Self> = unsafe { msg_send![super(this), init] };
        unsafe {
            NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
                TICK_SECS,
                &this,
                sel!(tick:),
                None,
                true,
            )
        };
        this.set(OFF);
        this
    }

    fn set(&self, choice: NSInteger) {
        let iv = self.ivars();
        *iv.awake.borrow_mut() = if choice == OFF { None } else { Awake::hold() };
        let on = iv.awake.borrow().is_some();
        iv.choice.set(if on { choice } else { OFF });

        iv.deadline.set(
            (on && choice > 0)
                .then(|| SystemTime::now() + Duration::from_secs(choice as u64 * 3600)),
        );

        if let Some(button) = iv.item.button(self.mtm()) {
            button.setImage(Some(&icon(if on { AWAKE } else { ASLEEP })));
        }
        self.paint();
    }

    pub fn paint(&self) {
        let active = self.ivars().choice.get();
        for (bg, b) in self.ivars().buttons.borrow().iter() {
            let on = b.tag() == active && active != OFF;
            let (fill, text) = if on {
                (green(), NSColor::whiteColor())
            } else {
                (NSColor::quaternaryLabelColor(), NSColor::labelColor())
            };
            bg.setFillColor(&fill);
            b.setContentTintColor(Some(&text));
        }
        if let Some(dot) = self.ivars().dot.borrow().as_ref() {
            dot.setImage(Some(&status_dot(active != OFF)));
        }
    }

    pub fn header_view(&self) -> Retained<NSView> {
        let mtm = self.mtm();
        let height = TITLE_TOP + TITLE_H + TITLE_BOTTOM;
        let view = NSView::initWithFrame(NSView::alloc(mtm), rect(0.0, 0.0, WIDTH, height));
        let y = TITLE_BOTTOM;

        let title = NSTextField::labelWithString(ns_string!("Vigil"), mtm);
        title.setFont(Some(&NSFont::boldSystemFontOfSize(15.0)));
        title.sizeToFit();
        let th = title.frame().size.height;
        title.setFrameOrigin(NSPoint::new(PAD_X, y + (TITLE_H - th) / 2.0));
        view.addSubview(&title);

        let dot = NSImageView::imageViewWithImage(&status_dot(false), mtm);
        let ds = dot.fittingSize();
        dot.setFrame(rect(
            WIDTH - PAD_X - ds.width,
            y + (TITLE_H - ds.height) / 2.0,
            ds.width,
            ds.height,
        ));
        view.addSubview(&dot);
        *self.ivars().dot.borrow_mut() = Some(dot);
        view
    }

    pub fn grid_view(&self) -> Retained<NSView> {
        let mtm = self.mtm();
        let height = 2.0 * (PAD_Y + BTN_H) + GAP;
        let view = NSView::initWithFrame(NSView::alloc(mtm), rect(0.0, 0.0, WIDTH, height));

        let top = height - PAD_Y - BTN_H;
        for (r, row) in ROWS.iter().enumerate() {
            for (c, &choice) in row.iter().enumerate() {
                let x = PAD_X + c as f64 * (BTN_W + GAP);
                let y = top - r as f64 * (BTN_H + GAP);
                let (bg, b) = self.button(choice, rect(x, y, BTN_W, BTN_H), mtm);
                view.addSubview(&bg);
                self.ivars().buttons.borrow_mut().push((bg, b));
            }
        }
        view
    }

    fn button(
        &self,
        choice: NSInteger,
        frame: NSRect,
        mtm: MainThreadMarker,
    ) -> (Retained<NSBox>, Retained<NSButton>) {
        let bg = NSBox::initWithFrame(NSBox::alloc(mtm), frame);
        bg.setBoxType(NSBoxType::Custom);
        bg.setTitlePosition(NSTitlePosition::NoTitle);
        bg.setBorderWidth(0.0);
        bg.setCornerRadius(RADIUS);
        bg.setContentViewMargins(NSSize::new(0.0, 0.0));

        let b = match choice {
            OFF => {
                let img = NSImage::imageWithSystemSymbolName_accessibilityDescription(
                    ns_string!("power"),
                    Some(ns_string!("Disable")),
                )
                .expect("SF Symbol inexistente");
                unsafe {
                    NSButton::buttonWithImage_target_action(
                        &img,
                        Some(self),
                        Some(sel!(choose:)),
                        mtm,
                    )
                }
            }
            _ => {
                let title = if choice == FOREVER {
                    "∞".into()
                } else {
                    format!("{choice}h")
                };
                unsafe {
                    NSButton::buttonWithTitle_target_action(
                        &NSString::from_str(&title),
                        Some(self),
                        Some(sel!(choose:)),
                        mtm,
                    )
                }
            }
        };
        b.setBordered(false);
        b.setFont(Some(&NSFont::systemFontOfSize_weight(13.0, unsafe {
            NSFontWeightMedium
        })));
        b.setTag(choice);
        bg.setContentView(Some(&b));
        (bg, b)
    }
}

#[link(name = "ServiceManagement", kind = "framework")]
unsafe extern "C" {}

const SM_ENABLED: NSInteger = 1;

fn login_service() -> Retained<AnyObject> {
    unsafe { msg_send![class!(SMAppService), mainAppService] }
}

fn login_enabled(service: &AnyObject) -> bool {
    let status: NSInteger = unsafe { msg_send![service, status] };
    status == SM_ENABLED
}

fn status_dot(on: bool) -> Retained<NSImage> {
    let name = unsafe {
        if on {
            NSImageNameStatusAvailable
        } else {
            NSImageNameStatusNone
        }
    };
    NSImage::imageNamed(name).expect("imagem de status do sistema")
}

fn rect(x: f64, y: f64, w: f64, h: f64) -> NSRect {
    NSRect::new(NSPoint::new(x, y), NSSize::new(w, h))
}

fn icon(pngs: [&[u8]; 2]) -> Retained<NSImage> {
    use objc2::AllocAnyThread;
    let size = NSSize::new(28.0, 22.0);
    let img = NSImage::initWithSize(NSImage::alloc(), size);
    for png in pngs {
        let rep =
            NSBitmapImageRep::imageRepWithData(&NSData::with_bytes(png)).expect("png inválido");
        rep.setSize(size);
        img.addRepresentation(&rep);
    }
    img
}

#[cfg(test)]
mod tests {
    use objc2::runtime::AnyClass;
    use objc2::sel;

    #[test]
    fn service_management_selectors_exist() {
        let cls = AnyClass::get(c"SMAppService").expect("SMAppService não encontrado");
        assert!(cls.class_method(sel!(mainAppService)).is_some());
        for s in [
            sel!(status),
            sel!(registerAndReturnError:),
            sel!(unregisterAndReturnError:),
        ] {
            assert!(
                cls.instance_method(s).is_some(),
                "seletor inexistente: {s:?}"
            );
        }
        super::login_enabled(&super::login_service());
    }
}
