use bevy::prelude::*;
use crossbeam_channel::{Receiver, Sender, unbounded};
use pyo3::prelude::*;
use pyo3::types::PyModule;
use std::ffi::CString;
use std::thread;

/* ---------------- Timer ---------------- */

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

/* ---------------- Python Runner ---------------- */

#[derive(Resource)]
struct ScriptRunner {
    busy: bool,
    job_tx: Sender<()>,
    result_rx: Receiver<PyResult<String>>,
}

fn start_python_worker() -> ScriptRunner {
    let (job_tx, job_rx) = unbounded::<()>();
    let (res_tx, res_rx) = unbounded::<PyResult<String>>();

    thread::spawn(move || {
        while job_rx.recv().is_ok() {
            let result = Python::attach(|py| -> PyResult<String> {
                let code =
                    std::fs::read_to_string("scripts/script.py").expect("cannot read script.py");

                let code_cstr = CString::new(code).unwrap();
                let filename = CString::new("script.py").unwrap();
                let module_name = CString::new("script").unwrap();

                let module = PyModule::from_code(py, &code_cstr, &filename, &module_name)?;

                let func = module.getattr("on_tick")?;
                let ret = func.call0()?;

                // Python: return "something"
                ret.extract::<String>()
            });

            let _ = res_tx.send(result);
        }
    });

    ScriptRunner {
        busy: false,
        job_tx,
        result_rx: res_rx,
    }
}

/* ---------------- Bevy System ---------------- */

fn run_python_script(
    mut runner: ResMut<ScriptRunner>,
    mut timer: ResMut<ScriptTimer>,
    time: Res<Time>,
) {
    timer.timer.tick(time.delta());

    /* 1️⃣ 如果 Python 跑完了，立刻应用结果 */
    if let Ok(result) = runner.result_rx.try_recv() {
        runner.busy = false;

        match result {
            Ok(value) => {
                info!("Apply python result: {}", value);
                // 👉 这里是你未来 apply command / mutate world 的地方
            }
            Err(err) => {
                warn!("Python error: {}", err);
            }
        }
    }

    /* 2️⃣ 到 tick 点，且 Python 空闲 → 发新 job */
    if timer.timer.just_finished() && !runner.busy {
        runner.busy = true;
        let _ = runner.job_tx.send(());
    }
}

/* ---------------- App ---------------- */

fn main() {
    App::new()
        .add_plugins(MinimalPlugins)
        .add_plugins(bevy::log::LogPlugin::default())
        .insert_resource(start_python_worker())
        .init_resource::<ScriptTimer>()
        .add_systems(Update, run_python_script)
        .run();
}
