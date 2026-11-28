//! The rewritten routines that wait for the frame (docs/PORT.md,
//! "Rewriting").  They can't be run on their own, so tools/
//! rewrite_check.py can't check them; the waits build (`make waits`)
//! keeps them and translates the rest, with the console's time, and
//! tools/port_check.py holds it to the original frame by frame.  So
//! they use nothing of the other rewritten modules (not in that build),
//! only `self.r_XXXXXX`.

mod frame;
mod wa_main;
mod wa_pads;
mod wa_screen;
mod wa_vint;
mod wb_menu;
mod wb_pages;
mod wc_lost;
mod wc_screen;
mod wc_start;
