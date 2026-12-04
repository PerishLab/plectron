mod support;

fn root() -> std::path::PathBuf {
    support::prepare()
}

fn compile(source: &str, template: &str) -> std::process::Output {
    let directory = tempfile::tempdir().unwrap();
    std::fs::write(
        directory.path().join("view.d.pt.ts"),
        pt::compile(template).unwrap().shape.declaration(),
    )
    .unwrap();
    std::fs::write(directory.path().join("main.ts"), source).unwrap();
    std::fs::write(directory.path().join("tsconfig.json"),
        r#"{"compilerOptions":{"strict":true,"noEmit":true,"module":"ESNext","moduleResolution":"Bundler","allowArbitraryExtensions":true,"types":[]},"include":["*.ts"]}"#).unwrap();
    plectron_check::command(&root(), "pnpm")
        .unwrap()
        .args(["exec", "tsc", "--project"])
        .arg(directory.path().join("tsconfig.json"))
        .output()
        .unwrap()
}

#[test]
fn projection() {
    let root = root();
    let projection = plectron_check::declarations::project(&root).unwrap();
    assert_eq!(projection.templates, 10);
    let path = projection.root().join("apps/typescript/src/view.d.pt.ts");
    let declaration = std::fs::read_to_string(path).unwrap();
    assert!(declaration.contains("increment:") && declaration.contains("count:"));
    assert!(!projection.root().join("types/pt.d.ts").exists());
    assert!(
        !projection
            .root()
            .join("apps/typescript/src/view.js")
            .exists()
    );
    assert_eq!(
        std::fs::read(projection.root().join("apps/typescript/src/main.ts")).unwrap(),
        std::fs::read(root.join("apps/typescript/src/main.ts")).unwrap()
    );
}

#[test]
fn structure() {
    let template = "<template tag=\"div\" @click={activate}><button ref=\"action\"></button><text ref=\"value\"/></template>";
    let prefix = "import Template from './view.pt'; const document = {createElement: (tag: string) => ({tag}), createTextNode: (text: string) => ({text})}; const view = Template(document); ";
    let output = compile(
        &format!(
            "{prefix}view.host.tag; view.refs.action.tag; view.refs.value.text; view.listen({{activate: () => {{}}}}, {{}});"
        ),
        template,
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    for (source, diagnostic) in [
        ("view.refs.missing;", "missing"),
        ("view.refs.value.tag;", "tag"),
        ("view.refs.action.text;", "text"),
        ("view.listen({}, {});", "activate"),
        ("view.listen({wrong: () => {}}, {});", "wrong"),
        ("view.dispose();", "dispose"),
    ] {
        let output = compile(&format!("{prefix}{source}"), template);
        assert!(!output.status.success(), "{source}");
        assert!(String::from_utf8_lossy(&output.stdout).contains(diagnostic));
    }
}

#[test]
fn absence() {
    let template = "<template tag=\"div\"><span ref=\"body\"></span></template>";
    let prefix = "import Template from './view.pt'; const document = {createElement: (tag: string) => ({tag})}; const view = Template(document); ";
    let output = compile(&format!("{prefix}view.refs.body.tag;"), template);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let output = compile(&format!("{prefix}view.listen({{}}, {{}});"), template);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("listen"));
}

#[test]
fn packages() {
    let directory = tempfile::tempdir().unwrap();
    for name in ["apps", "packages/套 件"] {
        std::fs::create_dir_all(directory.path().join(name)).unwrap();
    }
    std::fs::write(
        directory.path().join("tsconfig.json"),
        r#"{"compilerOptions":{}}"#,
    )
    .unwrap();
    std::fs::write(
        directory.path().join("packages/套 件/package.json"),
        r#"{"name":"@test/nested","exports":{".":"./index.ts","./view":"./view.ts"}}"#,
    )
    .unwrap();
    let projection = plectron_check::declarations::project(directory.path()).unwrap();
    let config: serde_json::Value =
        serde_json::from_slice(&std::fs::read(projection.config()).unwrap()).unwrap();
    assert_eq!(
        std::path::Path::new(config["compilerOptions"]["typeRoots"][0].as_str().unwrap()),
        directory.path().join("node_modules/@types")
    );
    for (alias, name) in [
        ("@test/nested", "index.ts"),
        ("@test/nested/view", "view.ts"),
    ] {
        assert_eq!(
            std::path::Path::new(
                config["compilerOptions"]["paths"][alias][0]
                    .as_str()
                    .unwrap()
            ),
            projection.root().join("packages/套 件").join(name)
        );
    }
}

#[test]
fn parallel() {
    let directory = tempfile::tempdir().unwrap();
    for name in ["apps", "packages"] {
        std::fs::create_dir(directory.path().join(name)).unwrap();
    }
    std::fs::write(
        directory.path().join("apps/view.pt"),
        "<template tag=\"div\"></template>",
    )
    .unwrap();
    std::fs::write(
        directory.path().join("apps/view.d.pt.ts"),
        "export default function Template(): any;",
    )
    .unwrap();
    let failure = plectron_check::declarations::project(directory.path())
        .err()
        .unwrap();
    assert!(failure.contains("parallel template declaration"));
}
