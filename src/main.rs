mod panel;
mod power;

use objc2::{MainThreadMarker, MainThreadOnly, sel};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSMenu, NSMenuItem, NSStatusBar,
    NSVariableStatusItemLength,
};
use objc2_foundation::ns_string;

use panel::Panel;

fn main() {
    let mtm = MainThreadMarker::new().expect("precisa rodar na main thread");
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);

    let item = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
    let panel = Panel::new(item.clone(), mtm);

    let menu = NSMenu::new(mtm);
    for view in [panel.header_view(), panel.grid_view()] {
        let entry = NSMenuItem::new(mtm);
        entry.setView(Some(&view));
        menu.addItem(&entry);
        menu.addItem(&NSMenuItem::separatorItem(mtm));
    }
    panel.paint();
    let login = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            NSMenuItem::alloc(mtm),
            ns_string!("Launch at Login"),
            Some(sel!(toggleLogin:)),
            ns_string!(""),
        )
    };
    unsafe { login.setTarget(Some(&panel)) };
    menu.addItem(&login);
    menu.addItem(&NSMenuItem::separatorItem(mtm));

    let quit = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            NSMenuItem::alloc(mtm),
            ns_string!("Quit Vigil"),
            Some(sel!(terminate:)),
            ns_string!("q"),
        )
    };
    menu.addItem(&quit);
    item.setMenu(Some(&menu));

    app.run();
}
