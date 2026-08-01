use {
    smash::{
        lua2cpp::*,
        app::{lua_bind::*, sv_animcmd, *},
        lib::lua_const::*,
        phx::Hash40,
    },
    smash_script::*,
    smashline::*,
};

static mut SCALE: f32 = 10.0;
static mut LAST_FRAME: f32 = -1.0;

// ---------- Fighter Frame ----------

unsafe extern "C" fn kirby_frame(fighter: &mut L2CFighterCommon) {
    let boma = fighter.module_accessor;

    // 1P以外は処理しない
    let entry_id = WorkModule::get_int(
        boma,
        *FIGHTER_INSTANCE_WORK_ID_INT_ENTRY_ID,
    ) as usize;

    if entry_id != 0 {
        return;
    }

    // 下アピール：2倍
    if ControlModule::check_button_trigger(
        boma,
        *CONTROL_PAD_BUTTON_APPEAL_LW,
    ) {
        SCALE *= 2.0;
    }

    // 横アピール：半分（最低10倍）
    if ControlModule::check_button_trigger(
        boma,
        *CONTROL_PAD_BUTTON_APPEAL_S_L,
    ) || ControlModule::check_button_trigger(
        boma,
        *CONTROL_PAD_BUTTON_APPEAL_S_R,
    ) {
        if SCALE > 10.0 {
            SCALE *= 0.5;

            if SCALE < 10.0 {
                SCALE = 10.0;
            }
        }
    }

    // サイズ
    PostureModule::set_owner_scale(boma, SCALE);

    // 攻撃倍率
    AttackModule::set_power_mul(boma, 4.0 * SCALE);

    // ふっとび倍率
    DamageModule::set_reaction_mul(boma, 0.0 / SCALE);

    // 防御倍率
    DamageModule::set_damage_mul(boma, 0.0 / SCALE);

    // 常時スーパーアーマー
    damage!(
        fighter,
        *MA_MSC_DAMAGE_DAMAGE_NO_REACTION,
        *DAMAGE_NO_REACTION_MODE_ALWAYS,
        0
    );

    // ==========================
    // 足音QUAKE（fighter_frame版）
    // ==========================

    let motion = MotionModule::motion_kind(boma);
    let frame = MotionModule::frame(boma);

    if motion == Hash40::new("walk_fast").hash {

        // 左足
        if LAST_FRAME < 7.0 && frame >= 7.0 {
            sv_animcmd::QUAKE(fighter.lua_state_agent);
        }

        // 右足
        if LAST_FRAME < 19.0 && frame >= 19.0 {
            sv_animcmd::QUAKE(fighter.lua_state_agent);
        }

        LAST_FRAME = frame;

        if MotionModule::is_end(boma) {
            LAST_FRAME = -1.0;
        }

    } else {
        LAST_FRAME = -1.0;
    }
}

// ---------- Effect ACMD ----------

unsafe extern "C" fn kirby_effect_walk(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::QUAKE(agent, *CAMERA_QUAKE_KIND_M);
    }
}

pub fn install() {
    Agent::new("kirby")
        .on_line(Main, kirby_frame)
        .effect_acmd(
            "effect_walk",
            kirby_effect_walk,
            Priority::Default,
        )
        .install();
}