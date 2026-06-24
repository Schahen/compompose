use wasmtime::*;
use wasmtime_wasi::{WasiCtxBuilder, p1::WasiP1Ctx};
use minifb::{Key, Window, WindowOptions};

struct MyState {
    wasi_ctx: WasiP1Ctx,
}

// 1. Define a helper function to break the compiler's type-inference loop
fn get_wasi_ctx(state: &mut MyState) -> &mut WasiP1Ctx {
    &mut state.wasi_ctx
}

fn main() -> Result<()> {
    println!("[Host] Initializing Wasmtime Engine...");
    let engine = Engine::default();

    let module = Module::from_file(&engine, "container.wasm")?;
    
    let mut linker: Linker<MyState> = Linker::new(&engine);

    // 2. Pass the helper function here instead of an inline closure
    wasmtime_wasi::p1::add_to_linker_sync(&mut linker, get_wasi_ctx)?;

    linker.func_wrap(
        "host_gui",
        "open_window",
        |_caller: Caller<'_, MyState>, width: i32, height: i32| {
            println!("[Host] Wasm requested a window of size {}x{}", width, height);

            let mut window = Window::new(
                "Native macOS Window via Wasm",
                width as usize,
                height as usize,
                WindowOptions::default(),
            ).expect("Failed to open window");

            while window.is_open() && !window.is_key_down(Key::Escape) {
                window.update();
            }
            println!("[Host] Window closed by user.");
        }
    )?;

    let wasi_ctx = WasiCtxBuilder::new()
        .inherit_stdout()
        .inherit_stderr()
        .build_p1(); 

    let mut store = Store::new(&engine, MyState { wasi_ctx });

    println!("[Host] Instantiating the Wasm module...");
    let instance = linker.instantiate(&mut store, &module)?;

    let main_func = instance.get_typed_func::<(), ()>(&mut store, "_start")?;

    println!("[Host] Handing control over to Wasm guest...\n---");
    main_func.call(&mut store, ())?;

    println!("---\n[Host] Wasm execution finished.");
    Ok(())
}