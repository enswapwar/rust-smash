use {
    smash::{
        lua2cpp::*,
        app::lua_bind::*,
        lib::lua_const::*,
    },
    smashline::*,
};

static mut INIT_SCALE: bool = false;

unsafe extern "C" fn kirby_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;

    let status = StatusModule::status_kind(boma);

    if status == *FIGHTER_STATUS_KIND_REBIRTH {
        INIT_SCALE = false;
    }

    if !INIT_SCALE && status != *FIGHTER_STATUS_KIND_ENTRY {
        PostureModule::set_owner_scale(boma, 10.0);
        INIT_SCALE = true;
    }
}

pub fn install() {
    Agent::new("kirby")
        .on_line(Main, kirby_frame)
        .install();
}