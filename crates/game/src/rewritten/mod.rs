//! Routines rewritten by hand (docs/PORT.md, "Rewriting"): readable Rust
//! in place of tools/recomp's translation, without the console's timing
//! (no `insn`).  Each is checked against the original call by call
//! (tools/rewrite_check.py) through its adapter (`adapters.rs`), the
//! original's registers to its arguments and its results back.

mod adapters;
mod a_cells;
mod a_motion;
mod a_objects;
mod a_random;
mod anim;
mod b_control;
mod b_state;
mod b_walk;
mod c_chase;
mod c_object;
mod c_spawn;
mod d_angle;
mod d_object;
mod d_pair;
mod d_random;
mod decode;
mod exceptions;
mod e_cell;
mod e_cell_task;
mod e_follow;
mod e_placed;
mod e_placed_task;
mod f_cell_timers;
mod families;
mod f_kinds;
mod f_objects;
mod f_records;
mod f_spread;
mod frame;
mod j_colours;
mod j_lines;
mod j_panel;
mod g_objects;
mod g_pads;
mod h_pad;
mod h_scroll;
mod h_search;
mod h_start;
mod h_vdp;
mod vdp;
mod z80;
mod z_code;
mod z_over;
mod z_title;
mod l_circle;
mod l_drops;
mod l_makers;
mod l_pieces;
mod l_sequence;
mod p_choice;
mod p_marks;
mod p_screens;
mod p_slide;
mod lo_map;
mod lo_object;
mod lookup;
mod map;
mod q_actors;
mod q_object;
mod q_stage;
mod q_states;
mod q_tasks;
mod o_input;
mod o_kinds;
mod o_menu;
mod o_menu_tasks;
mod o_tiles;
mod math;
mod memory;
mod sprite;
mod task;
mod i_pads;
mod i_palette;
mod i_queue;
mod i_load;
mod i_intro;
mod i_stage;
mod i_main;
mod k_kinds;
mod k_order;
mod k_text;
mod k_vdp;
mod k_z80;
mod k_stage;
mod k_tasks;
mod m_mover;
mod m_stage_a;
mod m_stage_b;
mod m_corners;
mod m_drop;
mod n_stage_a;
mod n_stage_b;
mod n_push;
mod n_kinds;
mod rr_orbit;
mod rr_flyer;
mod rr_ring;
mod rr_spin;
mod rr_wander;
mod rr_finale;
mod rr_drop;
mod s_walker;
mod s_pieces;
mod s_chain;
mod t_boss;
mod t_burst;
mod t_common;
mod t_helpers;
mod t_scene;
mod t_start;
mod t_turners;
mod u_drift;
mod u_makers;
mod u_scene;
mod u_script;
mod u_scripted;
mod u_staff;
mod v_wave;
mod v_sparks;
mod v_dissolve;
mod v_select;
mod w_ring;
mod w_choice;
mod wa_main;
mod wa_pads;
mod wa_screen;
mod wa_vint;
mod wb_menu;
mod wb_pages;
mod wc_lost;
mod wc_screen;
mod wc_start;
mod x_tasks;
mod x_object;
mod y_screen;
mod y_seq_a;
mod y_seq_b;
mod y_stage3;
mod ya_select;
mod ya_tasks;
mod yb_choice;
mod yb_ring_seq;
mod yb_seq;
mod yb_stage3;
mod yb_taken;
mod yb_wait;
mod zc_password;
mod zc_scene_a;
mod zc_scene_b;
mod zd_boss_a;
mod zd_boss_b;
mod zd_boss_c;
mod zd_boss_d;
mod yc_screen;
mod yc_squares;
mod yc_round;
mod yc_cell;

impl crate::Regs {
    /// The data and address registers, the flags clear: what a routine
    /// that hands its registers on to a family's routines (on `Regs`
    /// until step 4 of the interfaces, docs/ROADMAP.md) starts them
    /// from.
    pub(crate) fn bare(&self) -> crate::Regs {
        let r = self;
        crate::Regs {
            d0: r.d0,
            d1: r.d1,
            d2: r.d2,
            d3: r.d3,
            d4: r.d4,
            d5: r.d5,
            d6: r.d6,
            d7: r.d7,
            a0: r.a0,
            a1: r.a1,
            a2: r.a2,
            a3: r.a3,
            a4: r.a4,
            a5: r.a5,
            a6: r.a6,
            ..crate::Regs::default()
        }
    }

    /// d0-d7 and a0-a6 from `from`; the flags kept.
    pub(crate) fn set_registers(&mut self, from: &crate::Regs) {
        let flags = (self.x, self.n, self.z, self.v, self.c, self.unwound);
        *self = from.bare();
        (self.x, self.n, self.z, self.v, self.c, self.unwound) = flags;
    }
}
