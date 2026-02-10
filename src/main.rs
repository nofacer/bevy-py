use bevy::prelude::*;
use pyo3::prelude::*;
use pyo3::types::PyModule;
use std::ffi::CString;

fn main() {
    App::new()
        .add_plugins(MinimalPlugins)
        .init_resource::<ScriptTimer>()
        .add_systems(Update, run_python_script)
        .run();
}

#[derive(Resource)]
struct ScriptTimer {
    timer: Timer,
}

impl Default for ScriptTimer {
    fn default() -> Self {
        Self {
            timer: Timer::from_seconds(0.5, TimerMode::Repeating),
        }
    }
}

fn run_python_script(mut script_timer: ResMut<ScriptTimer>, time: Res<Time>) {
    script_timer.timer.tick(time.delta());

    if !script_timer.timer.just_finished() {
        return;
    }

    // ⚠️ Python 调用（同步）
    Python::attach(|py| -> PyResult<()> {
        // 读取脚本
        let code = std::fs::read_to_string("scripts/script.py").expect("cannot read script.py");

        // PyO3 0.28 要求 CStr
        let code_cstr = CString::new(code).unwrap();
        let filename = CString::new("script.py").unwrap();
        let module_name = CString::new("script").unwrap();

        // 加载模块
        let module = PyModule::from_code(py, &code_cstr, &filename, &module_name)?;

        // 调用 on_tick
        let func = module.getattr("on_tick")?;
        func.call0()?;

        Ok(())
    })
    .expect("python execution failed");
}
