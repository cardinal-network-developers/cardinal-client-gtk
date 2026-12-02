//! A layout that gives its one child at most a fraction of the width it is
//! given, at its start or its end, and never less than the child's own
//! minimum: a bubble's width as a fraction of the conversation's column,
//! not a fixed size (design language §4).

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use std::cell::Cell;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Fraction {
        pub fraction: Cell<f64>,
        pub end: Cell<bool>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Fraction {
        const NAME: &'static str = "CardinalFractionLayout";
        type Type = super::Fraction;
        type ParentType = gtk::LayoutManager;
    }

    impl ObjectImpl for Fraction {}

    impl Fraction {
        fn width_for(&self, c: &gtk::Widget, given: i32) -> i32 {
            let (min, nat, _, _) = c.measure(gtk::Orientation::Horizontal, -1);
            let most = (f64::from(given) * self.fraction.get()) as i32;
            nat.min(most).max(min).min(given.max(min))
        }
    }

    impl LayoutManagerImpl for Fraction {
        fn request_mode(&self, _: &gtk::Widget) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(
            &self,
            w: &gtk::Widget,
            orientation: gtk::Orientation,
            for_size: i32,
        ) -> (i32, i32, i32, i32) {
            let Some(c) = w.first_child() else {
                return (0, 0, -1, -1);
            };
            let at = match orientation {
                gtk::Orientation::Horizontal => -1,
                _ if for_size < 0 => -1,
                _ => self.width_for(&c, for_size),
            };
            let (min, nat, _, _) = c.measure(orientation, at);
            (min, nat, -1, -1)
        }

        fn allocate(&self, w: &gtk::Widget, width: i32, height: i32, _baseline: i32) {
            if let Some(c) = w.first_child() {
                let cw = self.width_for(&c, width);
                let x = if self.end.get() { width - cw } else { 0 };
                c.size_allocate(&gtk::Allocation::new(x, 0, cw, height), -1);
            }
        }
    }
}

glib::wrapper! {
    pub struct Fraction(ObjectSubclass<imp::Fraction>)
        @extends gtk::LayoutManager;
}

impl Fraction {
    pub fn new(fraction: f64, end: bool) -> Fraction {
        let f: Fraction = glib::Object::new();
        f.imp().fraction.set(fraction);
        f.imp().end.set(end);
        f
    }
}

mod unmeasured {
    use super::*;

    #[derive(Default)]
    pub struct Unmeasured;

    #[glib::object_subclass]
    impl ObjectSubclass for Unmeasured {
        const NAME: &'static str = "CardinalUnmeasuredLayout";
        type Type = super::Unmeasured;
        type ParentType = gtk::LayoutManager;
    }

    impl ObjectImpl for Unmeasured {}

    impl LayoutManagerImpl for Unmeasured {
        fn request_mode(&self, _: &gtk::Widget) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::ConstantSize
        }

        fn measure(
            &self,
            w: &gtk::Widget,
            orientation: gtk::Orientation,
            _: i32,
        ) -> (i32, i32, i32, i32) {
            let Some(c) = w.first_child() else {
                return (0, 0, -1, -1);
            };
            match orientation {
                gtk::Orientation::Vertical => (super::LEAST, super::LEAST, -1, -1),
                _ => {
                    let (min, nat, _, _) = c.measure(orientation, -1);
                    (min, nat, -1, -1)
                }
            }
        }

        fn allocate(&self, w: &gtk::Widget, width: i32, height: i32, _baseline: i32) {
            if let Some(c) = w.first_child() {
                c.size_allocate(&gtk::Allocation::new(0, 0, width, height), -1);
            }
        }
    }
}

/// The least height of a conversation in view.
const LEAST: i32 = 48;

glib::wrapper! {
    pub struct Unmeasured(ObjectSubclass<unmeasured::Unmeasured>)
        @extends gtk::LayoutManager;
}

/// Holds a scrolled page whose height the window never has to ask: it takes
/// what it is given. Asked, at each width the window tries as it is laid
/// out, a page of long texts breaks every one of them into lines again, at
/// widths it is never drawn at.
pub fn unmeasured(scrolled: &gtk::ScrolledWindow) -> gtk::Widget {
    let holder = adw::Bin::new();
    adw::prelude::BinExt::set_child(&holder, Some(scrolled));
    let layout: Unmeasured = glib::Object::new();
    holder.set_layout_manager(Some(layout));
    holder.upcast()
}
