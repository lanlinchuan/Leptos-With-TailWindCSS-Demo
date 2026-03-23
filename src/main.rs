use leptos::prelude::*;

#[component]
fn App() -> impl IntoView {
    let (count, set_count) = signal(0);

    view! {
        <main class="min-h-screen bg-slate-950 text-slate-100">
            <section class="mx-auto flex min-h-screen max-w-4xl items-center justify-center px-6 py-16">
                <div class="grid w-full gap-6 md:grid-cols-[1.1fr_0.9fr]">
                    <div class="space-y-6 text-left">
                        <span class="inline-flex rounded-full border border-cyan-400/30 bg-cyan-400/10 px-4 py-1 text-sm font-medium text-cyan-300">
                            "Leptos + Tailwind CSS"
                        </span>
                        <div class="space-y-4">
                            <h1 class="text-4xl font-bold tracking-tight sm:text-6xl">
                                "Hello, Leptos!"
                            </h1>
                            <p class="max-w-2xl text-base leading-7 text-slate-300 sm:text-lg">
                                "这个页面现在包含一个最小交互示例：Leptos 负责状态和事件，Tailwind 负责界面样式。"
                            </p>
                        </div>
                        <div class="flex flex-wrap gap-3 text-sm text-slate-300">
                            <code class="rounded-lg border border-slate-800 bg-slate-900 px-3 py-2 text-slate-200">
                                "trunk serve --open"
                            </code>
                            <code class="rounded-lg border border-slate-800 bg-slate-900 px-3 py-2 text-slate-200">
                                "npm run watch:css"
                            </code>
                        </div>
                    </div>

                    <div class="rounded-3xl border border-slate-800 bg-slate-900/80 p-6 shadow-2xl shadow-cyan-950/20 backdrop-blur">
                        <div class="space-y-6">
                            <div class="space-y-2">
                                <p class="text-sm font-medium uppercase tracking-[0.2em] text-cyan-300">
                                    "Counter Demo"
                                </p>
                                <h2 class="text-2xl font-semibold text-white">
                                    "Leptos 状态示例"
                                </h2>
                                <p class="text-sm leading-6 text-slate-400">
                                    "点击按钮会更新 Rust 里的 signal，界面会自动重新渲染。"
                                </p>
                            </div>

                            <div class="rounded-2xl border border-slate-800 bg-slate-950 p-6 text-center">
                                <p class="text-sm text-slate-400">"当前计数"</p>
                                <p class="mt-3 text-5xl font-bold text-cyan-300">
                                    {move || count.get().to_string()}
                                </p>
                            </div>

                            <div class="flex flex-wrap gap-3 justify-center">
                                <button
                                    class="rounded-xl bg-cyan-400 px-4 py-3 text-sm font-semibold text-slate-950 transition hover:bg-cyan-300"
                                    on:click=move |_| set_count.update(|value| *value += 1)
                                >
                                    "+1"
                                </button>
                                <button
                                    class="rounded-xl bg-slate-800 px-4 py-3 text-sm font-semibold text-slate-100 transition hover:bg-slate-700"
                                    on:click=move |_| set_count.update(|value| *value -= 1)
                                >
                                    "-1"
                                </button>
                                <button
                                    class="rounded-xl border border-slate-700 px-4 py-3 text-sm font-semibold text-slate-200 transition hover:bg-slate-800"
                                    on:click=move |_| set_count.set(0)
                                >
                                    "重置"
                                </button>
                            </div>
                        </div>
                    </div>
                </div>
            </section>
        </main>
    }
}

// 这个入口只在编译为 WebAssembly 时启用，也就是浏览器真正执行的版本。
#[cfg(target_arch = "wasm32")]
fn main() {
    // 让 Rust panic 以更友好的形式输出到浏览器开发者工具控制台。
    console_error_panic_hook::set_once();
    // 把根组件挂载到页面的 body 上，浏览器里才能看到 Leptos 渲染的内容。
    leptos::mount::mount_to_body(App);
}

// 这个入口用于非 wasm32 目标，例如直接执行 `cargo run` 时的本地程序。
// 当前项目是前端 CSR 应用，不会在本地窗口中渲染页面，所以这里只给出提示信息。
#[cfg(not(target_arch = "wasm32"))]
fn main() {
    println!("This Leptos app is intended to run in the browser via Trunk.");
}
