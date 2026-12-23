//! Chips beside each other, on as many lines as they take: libadwaita has a
//! box for it from 1.7 on, and this window is built for 1.5.

use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

const GAP: i32 = 6;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Wrap;

    #[glib::object_subclass]
    impl ObjectSubclass for Wrap {
        const NAME: &'static str = "LookWrap";
        type Type = super::Wrap;
        type ParentType = gtk::LayoutManager;
    }

    impl ObjectImpl for Wrap {}

    impl LayoutManagerImpl for Wrap {
        fn request_mode(&self, _: &gtk::Widget) -> gtk::SizeRequestMode {
            gtk::SizeRequestMode::HeightForWidth
        }

        fn measure(
            &self,
            b: &gtk::Widget,
            way: gtk::Orientation,
            size: i32,
        ) -> (i32, i32, i32, i32) {
            if way == gtk::Orientation::Vertical {
                let h = lay(b, if size < 0 { i32::MAX } else { size }, false);
                return (h, h, -1, -1);
            }
            let (min, sum) = kids(b)
                .iter()
                .map(|k| k.measure(way, -1))
                .fold((0, 0), |a, k| (a.0.max(k.0), a.1 + k.1 + GAP));
            (min, (sum - GAP).max(min), -1, -1)
        }

        fn allocate(&self, b: &gtk::Widget, w: i32, _: i32, _: i32) {
            lay(b, w, true);
        }
    }

    fn kids(b: &gtk::Widget) -> Vec<gtk::Widget> {
        std::iter::successors(b.first_child(), |k| k.next_sibling())
            .filter(|k| k.should_layout())
            .collect()
    }

    /// Puts them where they go in `w`, and answers how high that is.
    fn lay(b: &gtk::Widget, w: i32, put: bool) -> i32 {
        let (mut x, mut y, mut high) = (0, 0, 0);
        for k in kids(b) {
            let (min, nat, ..) = k.measure(gtk::Orientation::Horizontal, -1);
            let kw = nat.min(w).max(min);
            let kh = k.measure(gtk::Orientation::Vertical, kw).1;
            if x > 0 && x + kw > w {
                (x, y, high) = (0, y + high + GAP, 0);
            }
            if put {
                k.size_allocate(&gtk::Allocation::new(x, y, kw, kh), -1);
            }
            x += kw + GAP;
            high = high.max(kh);
        }
        y + high
    }
}

glib::wrapper! {
    pub struct Wrap(ObjectSubclass<imp::Wrap>) @extends gtk::LayoutManager;
}

/// An empty box of that kind.
pub fn chips() -> gtk::Box {
    let b = gtk::Box::builder().hexpand(true).build();
    b.set_layout_manager(Some(glib::Object::new::<Wrap>()));
    b
}
