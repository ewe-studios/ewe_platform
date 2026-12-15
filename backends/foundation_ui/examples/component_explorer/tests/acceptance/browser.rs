use std::{net::TcpListener, path::Path, sync::Arc, thread, time::Duration};

use component_explorer::language::CASES;
use foundation_browser::{supervisor::TestBrowserProfile, web, BrowserDriver, LaunchConfig, Page};
use foundation_context::Ctx;
use foundation_core::valtron::block_on_future_scoped;
use foundation_ui_http::http::{
    get,
    native::handlers::static_file::{StaticFileConfig, StaticFileHandler},
    shared::app::HttpApp,
    Serve, ShutdownSignal,
};

pub(super) const TIMEOUT: Duration = Duration::from_secs(8);
pub(super) const POLL: Duration = Duration::from_millis(25);

pub(super) struct Loopback {
    stop: Arc<ShutdownSignal>,
    worker: Option<thread::JoinHandle<()>>,
}

impl Drop for Loopback {
    fn drop(&mut self) {
        self.stop.turn_on();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

pub(super) fn read(page: &Page<'_>, name: &str, text: &str) {
    let selector = format!("#{name}");
    let locator = page.locator(&selector);
    block_on_future_scoped(page.wait_for_observation(text, TIMEOUT, POLL, || {
        locator.text().map(|actual| (actual == text).then_some(()))
    }))
    .unwrap_or_else(|error| panic!("Read {selector}: {error}. Observed: {:?}", locator.text()));
}

pub(super) fn command(page: &Page<'_>, expected: &str) {
    read(page, "file-command", expected);
    let command = page.locator("button#file-command");
    assert_eq!(
        command.attribute("aria-label").unwrap().as_deref(),
        Some(expected)
    );
}

pub(super) fn capture(page: &Page<'_>, mode: &str, case: &str) {
    if let Some(directory) = std::env::var_os("EWE_EXPLORER_CAPTURES") {
        page.screenshot(Path::new(&directory).join(format!("{mode}-{case}.png")))
            .unwrap();
    }
}

pub(super) fn wait_until_ready(page: &Page<'_>) {
    block_on_future_scoped(
        page.wait_for_observation("explorer ready", TIMEOUT, POLL, || {
            page.eval("document.getElementById('application')?.dataset.ready === 'true'")
                .map(|value| (value.as_bool() == Some(true)).then_some(()))
        }),
    )
    .unwrap();
}

pub(super) fn assert_focused(page: &Page<'_>, name: &str) {
    assert_eq!(page.eval("document.activeElement.id").unwrap(), name);
}

pub(super) fn click(page: &Page<'_>, name: &str) {
    let selector = format!("#{name}");
    let control = page.locator(&selector);
    control.scroll_into_view().unwrap();
    control.click().unwrap();
}

fn open_stories(page: &Page<'_>) {
    let section = page.locator("#story-section");
    if !section.is_visible().unwrap() {
        click(page, "catalog-stories");
        block_on_future_scoped(
            page.wait_for_observation("Stories section", TIMEOUT, POLL, || {
                section.is_visible().map(|visible| visible.then_some(()))
            }),
        )
        .expect("Open the Stories section");
    }
}

pub(super) fn open_story(page: &Page<'_>, name: &str) {
    open_stories(page);
    click(page, name);
}

pub(super) fn run_browser(
    app: HttpApp<Arc<dyn Serve>>,
    ctx: Ctx,
    check: impl FnOnce(&BrowserDriver, &Page<'_>, &str),
) {
    let (_service, address) = serve_loopback(app);
    with_browser(ctx, &format!("http://{address}"), check);
}

pub(super) fn serve_loopback(app: HttpApp<Arc<dyn Serve>>) -> (Loopback, std::net::SocketAddr) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let stop = Arc::new(ShutdownSignal::new());
    let signal = Arc::clone(&stop);
    let worker = thread::spawn(move || {
        app.server(&address.to_string())
            .serve_with_listener(&listener, &signal);
    });
    (
        Loopback {
            stop,
            worker: Some(worker),
        },
        address,
    )
}

pub(super) fn with_browser(
    ctx: Ctx,
    address: &str,
    check: impl FnOnce(&BrowserDriver, &Page<'_>, &str),
) {
    let profile = TestBrowserProfile::create(env!("CARGO_MANIFEST_DIR"), &ctx).unwrap();
    let config = LaunchConfig::default()
        .ctx(ctx)
        .headless(!web::is_headful())
        .test_profile(profile);
    let browser = BrowserDriver::launch(config).unwrap();
    let page = browser.new_page().unwrap();
    check(&browser, &page, address);
    drop(page);
    browser.close().expect("Close the isolated browser");
}

fn check_cases(page: &Page<'_>, mode: &str, open: impl Fn(&Page<'_>, &str)) {
    let captures = std::env::var_os("EWE_LANGUAGE_CAPTURES");
    for case in CASES {
        open(page, case.name);

        match case.name {
            "focused-command" => {
                command(page, "File");
                page.locator("#show-catalog").press("Tab").unwrap();
                assert_focused(page, "file-command");
                // Dispatch an update without moving the command's keyboard focus.
                page.eval("document.getElementById('refresh-file-list').click()")
                    .unwrap();
                read(page, "next-file", "Archive");
                assert_focused(page, "file-command");
                // Apply a language selection independently of the command's keyboard focus.
                page.eval("document.getElementById('language-fr').click()")
                    .unwrap();
                command(page, "Fichier");
                assert_focused(page, "file-command");
                read(page, "language-navigation", "Langue");
                read(page, "files-heading", "Fichiers");
                read(page, "language-options", "Langues disponibles");
                read(
                    page,
                    "refresh-file-list",
                    "Actualiser la liste des fichiers",
                );
                read(page, "photo-counter", "Photo 2 sur 5");
                click(page, "file-command");
                read(page, "file-menu-count", "Ouvertures du menu Fichier : 1");
            }
            "missing-command" => {
                click(page, "language-fr");
                read(page, "language-navigation", "Langue");
                command(page, "File");
                click(page, "file-command");
                read(page, "file-menu-count", "Ouvertures du menu Fichier : 1");
            }
            "updated-list" => {
                command(page, "Fichier");
                click(page, "refresh-file-list");
                read(page, "next-file", "Archive");
                command(page, "Fichier");
            }
            "concurrent-list" => {
                click(page, "refresh-file-list");
                read(page, "next-file", "Archive");
                click(page, "language-fr");
                command(page, "Fichier");
            }
            "photo-order" => {
                click(page, "language-ja");
                read(page, "photo-counter", "5枚中2枚目");
                read(page, "selected-photo", "選択中の写真：2枚目");
            }
            "private-name" => {
                click(page, "language-fr");
                command(page, "Fichier");
                read(page, "private-file-name", "File {draft}");
            }
            "missing-counter" => {
                click(page, "language-fr");
                command(page, "Fichier");
                read(page, "photo-counter", "Photo 2 of 5");
            }
            name => panic!("Add browser checks for {name}"),
        }
        if case.name != "private-name" {
            read(page, "private-file-name", "File");
        }
        if let Some(path) = &captures {
            page.screenshot(Path::new(path).join(format!("{mode}-{}.png", case.name)))
                .unwrap();
        }
        if case.name == "focused-command" {
            assert_focused(page, "file-command");
            page.eval("document.getElementById('show-catalog').click()")
                .unwrap();
            read(page, "catalog-title", "Explorateur de composants");
            read(
                page,
                "focused-command",
                "Changer de langue en cours de travail",
            );
            assert_eq!(
                page.eval("document.getElementById('file-command') === null")
                    .unwrap(),
                true
            );
            assert_focused(page, "");
            open_story(page, "focused-command");
            command(page, "Fichier");
            read(page, "next-file", "Archive");
            click(page, "refresh-file-list");
            read(page, "next-file", "Notes");
            click(page, "language-en");
            command(page, "File");
            read(page, "language-navigation", "Language");
            read(page, "photo-counter", "Photo 2 of 5");
            read(page, "private-file-name", "File");
        }
    }
}

struct Translation {
    tag: &'static str,
    labels: [&'static str; 10],
    headings: [&'static str; 2],
    cases: [&'static str; 7],
}

const TRANSLATIONS: &[Translation] = &[
    Translation {
        tag: "fr",
        labels: [
            "Langue",
            "Explorateur de composants",
            "Fichiers",
            "Fichier",
            "Ouvertures du menu Fichier : 1",
            "Photo 2 sur 5",
            "Photo sélectionnée : 2",
            "Actualiser la liste des fichiers",
            "Langues disponibles",
            "Changer de langue en cours de travail",
        ],
        headings: ["Langue et commandes", "Catalogue de messages"],
        cases: [
            "Changer de langue en cours de travail",
            "Lire une commande sans traduction",
            "Continuer après une mise à jour",
            "Garder ma place quand la langue change",
            "Lire un compteur dans son ordre naturel",
            "Conserver un nom personnel",
            "Continuer si une traduction manque",
        ],
    },
    Translation {
        tag: "ja",
        labels: [
            "言語",
            "コンポーネントエクスプローラー",
            "ファイル一覧",
            "ファイル",
            "［ファイル］メニューを開いた回数：1回",
            "5枚中2枚目",
            "選択中の写真：2枚目",
            "ファイル一覧を更新",
            "選べる言語",
            "作業中に言語を切り替える",
        ],
        headings: ["言語とコマンド", "メッセージカタログ"],
        cases: [
            "作業中に言語を切り替える",
            "翻訳のないコマンドを読む",
            "更新後も作業を続ける",
            "言語が変わっても作業位置を保つ",
            "件数を自然な語順で読む",
            "自分で付けた名前をそのまま保つ",
            "翻訳がなくても作業を続ける",
        ],
    },
    Translation {
        tag: "ar",
        labels: [
            "اللغة",
            "مستكشف المكوّنات",
            "الملفات",
            "ملف",
            "عدد مرات فتح قائمة «ملف»: 1",
            "الصورة 2 من 5",
            "الصورة المحددة: 2",
            "تحديث قائمة الملفات",
            "اللغات المتاحة",
            "تغيير اللغة أثناء العمل",
        ],
        headings: ["اللغة والأوامر", "كتالوج الرسائل"],
        cases: [
            "تغيير اللغة أثناء العمل",
            "قراءة أمر بلا ترجمة",
            "متابعة العمل بعد التحديث",
            "الاحتفاظ بموضعي عند تغيير اللغة",
            "قراءة العدد بترتيب طبيعي",
            "الإبقاء على الاسم الشخصي كما هو",
            "متابعة العمل عند غياب الترجمة",
        ],
    },
    Translation {
        tag: "en",
        labels: [
            "Language",
            "Component Explorer",
            "Files",
            "File",
            "File menu opens: 1",
            "Photo 2 of 5",
            "Selected photo: 2",
            "Refresh file list",
            "Language options",
            "Change language while working",
        ],
        headings: ["Language and commands", "Message catalog"],
        cases: [
            "Change language while working",
            "Read a command without a translation",
            "Continue after an update",
            "Keep my place when the language changes",
            "Read a count in its natural order",
            "Keep a personal name intact",
            "Continue when a translation is unavailable",
        ],
    },
];

pub(super) fn check_direction(page: &Page<'_>, id: &str, tag: &str) {
    let direction = if tag == "ar" { "rtl" } else { "ltr" };
    let root = page.locator(&format!("#{id}"));
    assert_eq!(root.attribute("lang").unwrap().as_deref(), Some(tag));
    assert_eq!(root.attribute("dir").unwrap().as_deref(), Some(direction));
    let child = if id == "language-case" {
        "file-command"
    } else {
        "catalog-title"
    };
    assert_eq!(
        page.eval(&format!(
            "getComputedStyle(document.getElementById('{child}')).direction"
        ))
        .unwrap(),
        direction
    );
    if id == "language-case" {
        let on_right = page.eval("(() => { const body = document.getElementById('language-content').getBoundingClientRect(); const button = document.getElementById('file-command').getBoundingClientRect(); return button.left + button.width / 2 > body.left + body.width / 2; })()")
            .unwrap();
        assert_eq!(on_right.as_bool(), Some(direction == "rtl"));
    }
}

fn check_translations(page: &Page<'_>) {
    let label_ids = [
        "language-navigation",
        "show-catalog",
        "files-heading",
        "file-command",
        "file-menu-count",
        "photo-counter",
        "selected-photo",
        "refresh-file-list",
        "language-options",
        "language-heading",
    ];
    let mut menu_opened = "File menu opens: 1";
    for translation in TRANSLATIONS {
        click(page, "file-command");
        read(page, "file-menu-count", menu_opened);
        assert_focused(page, "file-command");
        // Change the language while keyboard focus remains on the command.
        page.eval(&format!(
            "document.getElementById('language-{}').click()",
            translation.tag
        ))
        .unwrap();
        let catalog_control = match translation.tag {
            "fr" => "Composants",
            "ja" => "コンポーネント",
            "ar" => "المكوّنات",
            _ => "Components",
        };
        for (id, expected) in label_ids.into_iter().zip(translation.labels) {
            read(
                page,
                id,
                if id == "show-catalog" {
                    catalog_control
                } else {
                    expected
                },
            );
        }
        command(page, translation.labels[3]);
        check_direction(page, "language-case", translation.tag);
        assert_focused(page, "file-command");
        for (tag, endonym) in [
            ("en", "English"),
            ("fr", "Français"),
            ("ja", "日本語"),
            ("ar", "العربية"),
        ] {
            read(page, &format!("language-{tag}"), endonym);
        }
        read(page, "private-file-name", "File");
        read(page, "next-file", "Notes");
        click(page, "refresh-file-list");
        read(page, "next-file", "Archive");
        command(page, translation.labels[3]);
        click(page, "show-catalog");
        read(page, "catalog-title", translation.labels[1]);
        check_direction(page, "component-catalog", translation.tag);
        open_stories(page);
        read(page, "command-group", translation.headings[0]);
        read(page, "catalog-group", translation.headings[1]);
        for (case, expected) in CASES.iter().zip(translation.cases) {
            read(page, case.name, expected);
        }
        open_story(page, "updated-list");
        read(page, "language-heading", translation.cases[2]);
        check_direction(page, "language-case", translation.tag);
        command(page, translation.labels[3]);
        click(page, "show-catalog");
        read(page, "catalog-title", translation.labels[1]);
        open_story(page, "private-name");
        read(page, "language-heading", translation.cases[5]);
        read(page, "private-file-name", "File {draft}");
        click(page, "show-catalog");
        read(page, "catalog-title", translation.labels[1]);
        open_story(page, "focused-command");
        read(page, "language-heading", translation.cases[0]);
        menu_opened = translation.labels[4];
    }
}

#[test]
#[ignore = "Requires an installed Chromium browser"]
fn language_cases_use_the_explorer_document_and_actions() {
    let ctx = foundation_core::env::host();
    let mut app = component_explorer::server::app(ctx.clone()).unwrap();
    super::focus_fixture::mount(&mut app);
    run_browser(app, ctx, |_, page, address| {
        check_cases(page, "server", |page, name| {
            page.goto(&format!("{address}/language/{name}")).unwrap();
            wait_until_ready(page);
        });

        page.goto(&format!("{address}/language/focused-command"))
            .unwrap();
        wait_until_ready(page);
        check_translations(page);

        page.goto(&format!("{address}/focus-contract")).unwrap();
        wait_until_ready(page);
        click(page, "test-command");
        assert_focused(page, "test-command");
        page.eval("document.getElementById('disable-command').click()")
            .unwrap();
        read(page, "test-command", "Disabled command");
        assert_eq!(
            page.eval("document.getElementById('test-command').disabled")
                .unwrap(),
            true
        );
        assert_focused(page, "");
    });
}

pub(super) fn local_app(ctx: Ctx) -> HttpApp<Arc<dyn Serve>> {
    let dist = Path::new(env!("CARGO_MANIFEST_DIR")).join("web/dist");
    let index = dist.join("index.html");
    assert!(
        index.is_file(),
        "Build the Component Explorer with ewe_ui build --target web"
    );
    let mut app = HttpApp::with_context(ctx);
    app.router
        .at(
            "/",
            get(StaticFileHandler::file(index, StaticFileConfig::default())),
        )
        .unwrap();
    app.router
        .at("/*", get(StaticFileHandler::new(dist)))
        .unwrap();
    app
}

#[test]
#[ignore = "Requires Chromium and the Component Explorer web build"]
fn language_cases_use_the_installed_web_application() {
    let ctx = foundation_core::env::host();
    let app = local_app(ctx.clone());
    run_browser(app, ctx, |_, page, address| {
        check_cases(page, "local", |page, name| {
            page.goto(address).unwrap();
            wait_until_ready(page);
            open_story(page, name);
            let heading = if name == "updated-list" {
                "Langue"
            } else {
                "Language"
            };
            read(page, "language-navigation", heading);
        });
        page.goto(address).unwrap();
        wait_until_ready(page);
        open_story(page, "focused-command");
        read(page, "language-navigation", "Language");
        check_translations(page);
    });
}
#[test]
#[ignore = "Requires an installed Chromium browser"]
fn server_documents_keep_independent_languages_and_files() {
    let ctx = foundation_core::env::host();
    let app = component_explorer::server::app(ctx.clone()).unwrap();
    run_browser(app, ctx, |browser, first, address| {
        first
            .goto(&format!("{address}/language/focused-command"))
            .unwrap();
        wait_until_ready(first);
        click(first, "language-fr");
        command(first, "Fichier");
        click(first, "file-command");
        read(first, "file-menu-count", "Ouvertures du menu Fichier : 1");
        click(first, "refresh-file-list");
        read(first, "next-file", "Archive");

        let second = browser.new_page().unwrap();
        second
            .goto(&format!("{address}/language/private-name"))
            .unwrap();
        wait_until_ready(&second);
        second.activate().unwrap();
        click(&second, "language-ja");
        command(&second, "ファイル");
        read(&second, "private-file-name", "File {draft}");
        read(&second, "next-file", "Notes");

        first.activate().unwrap();
        click(first, "show-catalog");
        read(first, "catalog-title", "Explorateur de composants");
        open_story(first, "focused-command");
        command(first, "Fichier");
        read(first, "next-file", "Archive");
        read(first, "private-file-name", "File");
        read(first, "file-menu-count", "Ouvertures du menu Fichier : 1");
        click(first, "refresh-file-list");
        read(first, "next-file", "Notes");

        second.activate().unwrap();
        click(&second, "show-catalog");
        read(&second, "catalog-title", "コンポーネントエクスプローラー");
        open_story(&second, "private-name");
        command(&second, "ファイル");
        click(&second, "refresh-file-list");
        read(&second, "next-file", "Archive");
        read(&second, "private-file-name", "File {draft}");
        command(first, "Fichier");
        read(first, "next-file", "Notes");
    });
}
