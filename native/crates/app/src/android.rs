use android_activity::AndroidApp;

#[unsafe(no_mangle)]
pub fn android_main(app: AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );

    gpui_mobile::android::jni::run_native_activity(app, |_cx| {
        // TODO: open the workbench window here.
    });
}
