//! Heurísticas do Vigia: comandos perigosos, código ofuscado, typosquat e a lista do que é
//! conhecido e normal (para não dar alarme falso).

// #region Listas
/// Pacotes npm populares (alvo comum de typosquat).
pub const NPM_POPULARES: &[&str] = &[
    "react", "react-dom", "vue", "angular", "svelte", "next", "nuxt", "express", "koa", "fastify", "lodash", "underscore",
    "axios", "request", "node-fetch", "chalk", "commander", "yargs", "debug", "moment", "dayjs", "date-fns", "uuid",
    "classnames", "typescript", "webpack", "vite", "rollup", "esbuild", "babel-core", "@babel/core", "eslint", "prettier",
    "jest", "mocha", "chai", "vitest", "cypress", "puppeteer", "playwright", "electron", "socket.io", "ws", "mongoose",
    "mongodb", "mysql", "mysql2", "pg", "redis", "ioredis", "sequelize", "prisma", "knex", "jsonwebtoken", "bcrypt",
    "bcryptjs", "dotenv", "cors", "helmet", "body-parser", "cookie-parser", "multer", "nodemon", "rimraf", "glob",
    "minimist", "semver", "colors", "inquirer", "ora", "fs-extra", "cross-env", "concurrently", "zod", "rxjs", "tslib",
    "core-js", "jquery", "bootstrap", "tailwindcss", "postcss", "autoprefixer", "sass", "less", "styled-components",
    "redux", "react-redux", "react-router", "react-router-dom", "graphql", "apollo-server", "three", "d3", "chart.js",
    "sharp", "jimp", "nodemailer", "passport", "async", "bluebird", "cheerio", "marked", "highlight.js", "qs",
    "body-parser", "event-stream", "ua-parser-js", "coa", "rc", "node-ipc", "discord.js", "ethers", "web3",
];

/// Crates populares.
pub const CRATES_POPULARES: &[&str] = &[
    "serde", "serde_json", "serde_derive", "tokio", "rand", "regex", "clap", "anyhow", "thiserror", "log", "env_logger",
    "tracing", "chrono", "time", "reqwest", "hyper", "axum", "actix-web", "futures", "async-trait", "lazy_static",
    "once_cell", "itertools", "libc", "bytes", "uuid", "base64", "hex", "sha2", "md5", "url", "syn", "quote",
    "proc-macro2", "bitflags", "cfg-if", "num", "rayon", "crossbeam", "parking_lot", "smallvec", "indexmap",
    "hashbrown", "toml", "zbus", "dirs", "tempfile", "walkdir", "glob", "flate2", "zip", "tar", "openssl", "rustls",
    "ring", "sqlx", "diesel", "rusqlite", "image", "winit", "wgpu", "ureq", "colored", "indicatif", "structopt",
];

/// Pacotes do PyPI populares.
pub const PYPI_POPULARES: &[&str] = &[
    "requests", "urllib3", "numpy", "pandas", "scipy", "matplotlib", "django", "flask", "fastapi", "pydantic",
    "sqlalchemy", "pytest", "setuptools", "wheel", "pip", "six", "python-dateutil", "pyyaml", "boto3", "botocore",
    "certifi", "idna", "charset-normalizer", "cryptography", "pillow", "beautifulsoup4", "lxml", "jinja2", "click",
    "colorama", "tqdm", "scikit-learn", "tensorflow", "torch", "keras", "opencv-python", "selenium", "pymongo",
    "psycopg2", "redis", "celery", "aiohttp", "httpx", "uvicorn", "gunicorn", "openai", "anthropic", "transformers",
    "python-dotenv", "paramiko", "pyjwt", "rich", "typer", "black", "flake8", "mypy",
];

/// Nomes legítimos que ficam a uma letra de um popular (não são typosquat).
pub const PARECIDOS_LEGITIMOS: &[&str] = &[
    "color", "preact", "args", "just", "nest", "react-is", "vuex", "glow", "libm", "md-5", "tide", "boto", "jinja",
    "psycopg", "mysqlx", "redux", "redis", "chalk", "cors", "core", "less", "jest", "uuid", "async", "time", "toml",
    "rand", "ring", "hex", "num", "nom", "bytes", "debug", "colors", "yargs", "glob", "globs", "chai", "vite",
];

/// Pacotes npm que rodam script de instalação por um bom motivo (binário nativo, aviso de
/// licença). Script desses pacotes não vira aviso, a menos que traga comando perigoso.
pub const NPM_INSTALACAO_CONHECIDA: &[&str] = &[
    "esbuild", "sharp", "@swc/core", "fsevents", "core-js", "core-js-pure", "puppeteer", "electron", "node-sass", "bcrypt",
    "sqlite3", "better-sqlite3", "canvas", "cypress", "husky", "protobufjs", "nx", "@parcel/watcher", "msw", "es5-ext",
    "playwright", "playwright-core", "@playwright/test", "node-gyp", "deasync", "re2", "argon2", "utf-8-validate",
    "bufferutil", "cpu-features", "ssh2", "spawn-sync", "nodemon", "@sentry/cli", "@biomejs/biome", "@prisma/engines",
    "prisma", "@prisma/client", "lefthook", "simple-git-hooks", "vue-demi", "styled-components", "yarn", "pnpm",
    "unrs-resolver", "@nativescript/core", "@tailwindcss/oxide", "lmdb", "msgpackr-extract", "@nestjs/core", "aws-sdk", "keytar", "grpc",
];

/// Crates cujo build.rs baixa binário por projeto oficial (vira INFO, não alarme).
pub const CRATES_BUILD_REDE_CONHECIDO: &[&str] = &["skia-bindings", "openssl-src", "aws-lc-sys", "ring", "onnxruntime-sys", "ort-sys", "v8", "rusty_v8", "tauri-build", "pyo3-build-config"];

// Typosquat que só corta ou acrescenta o fim (body-parse × body-parser) é menos provável de ser golpe
pub fn nivel_typo(nome: &str, popular: &str) -> super::modelo::Nivel {
    let n = nome.to_lowercase();
    if popular.starts_with(&n) || n.starts_with(popular) { super::modelo::Nivel::Medio } else { super::modelo::Nivel::Alto }
}

/// Comandos de script npm que são rotina (não viram aviso no projeto do próprio usuário).
pub const NPM_SCRIPTS_ROTINA: &[&str] = &[
    "husky", "husky install", "patch-package", "node-gyp rebuild", "prebuild-install", "tsc", "npm run build",
    "ngcc", "svelte-kit sync", "nuxt prepare", "nuxi prepare", "lefthook install", "simple-git-hooks", "is-ci || husky install",
    "electron-builder install-app-deps", "playwright install", "prisma generate", "panda codegen",
];
// #endregion

// #region Comandos perigosos
// Procura sinais de "baixar e executar", shell reverso ou roubo de credencial no texto
pub fn comando_perigoso(texto: &str) -> Option<&'static str> {
    let t = texto.to_lowercase();
    let baixa = t.contains("curl ") || t.contains("wget ") || t.contains("invoke-webrequest") || t.contains("iwr ");
    let executa = |s: &str| {
        ["| sh", "|sh", "| bash", "|bash", "| zsh", "| python", "|python", "| node", "| iex", "|iex", "| sudo"]
            .iter()
            .any(|p| s.contains(p))
    };
    if baixa && executa(&t) {
        return Some("baixa um programa da internet e executa na hora (curl/wget | sh)");
    }
    if (t.contains("bash -c") || t.contains("sh -c")) && t.contains("$(curl") {
        return Some("baixa e executa um script da internet");
    }
    if t.contains("/dev/tcp/") || t.contains("nc -e") || t.contains("ncat -e") || t.contains("bash -i >&") || t.contains("socat exec:") {
        return Some("abre um shell para outra máquina controlar este PC (shell reverso)");
    }
    if t.contains("base64 -d") || t.contains("base64 --decode") {
        if executa(&t) || t.contains("eval") {
            return Some("decodifica um conteúdo escondido em base64 e executa");
        }
    }
    if t.contains("powershell") && (t.contains("-enc") || t.contains("-encodedcommand")) {
        return Some("executa um comando PowerShell escondido");
    }
    if (t.contains(".ssh/id_") || t.contains(".aws/credentials") || t.contains(".npmrc") || t.contains("/.gnupg") || t.contains(".config/gh/hosts"))
        && (baixa || t.contains("fetch(") || t.contains("http.request") || t.contains("https.request") || t.contains("requests.post"))
    {
        return Some("lê credenciais do PC (chave SSH, tokens) e manda pela rede");
    }
    if t.contains("discord.com/api/webhooks") || t.contains("discordapp.com/api/webhooks") || t.contains("api.telegram.org/bot") {
        return Some("manda dados para um webhook do Discord/Telegram (forma comum de roubo de dados)");
    }
    if baixa && (t.contains("chmod +x") || t.contains("chmod 7") || t.contains("chmod 5")) {
        return Some("baixa um arquivo, marca como executável e roda");
    }
    None
}
// #endregion

// #region Ofuscação
// Sinais de código escondido de propósito (não só minificado)
pub fn ofuscado(texto: &str) -> Option<String> {
    let amostra: &str = if texto.len() > 400_000 { &texto[..fronteira(texto, 400_000)] } else { texto };
    let hex_vars = conta(amostra, "_0x");
    if hex_vars >= 15 {
        return Some(format!("{hex_vars} nomes no formato _0x… (padrão de ofuscador)"));
    }
    let escapes = conta(amostra, "\\x");
    let decodifica = amostra.contains("atob(") || amostra.contains("'base64')") || amostra.contains("\"base64\")") || amostra.contains("b64decode(");
    let executa = amostra.contains("eval(") || amostra.contains("Function(") || amostra.contains("exec(") || amostra.contains("vm.runIn") || amostra.contains("child_process");
    if decodifica && executa {
        return Some("decodifica texto escondido (base64) e executa".into());
    }
    if escapes >= 200 && executa {
        return Some(format!("{escapes} caracteres escritos como \\x.. e código executado na hora"));
    }
    let longa = amostra.lines().map(str::len).max().unwrap_or(0);
    if longa > 5_000 && executa && literal_longo(amostra) {
        return Some(format!("linha de {longa} caracteres com um texto codificado enorme e eval/exec"));
    }
    None
}

// Conta as ocorrências de `agulha`
fn conta(texto: &str, agulha: &str) -> usize {
    texto.matches(agulha).count()
}

// Há um literal de mais de 2000 caracteres só de base64/hex?
fn literal_longo(texto: &str) -> bool {
    let mut seguidos = 0usize;
    for c in texto.chars() {
        if c.is_ascii_alphanumeric() || c == '+' || c == '/' || c == '=' {
            seguidos += 1;
            if seguidos > 2000 {
                return true;
            }
        } else {
            seguidos = 0;
        }
    }
    false
}

// Maior índice <= n que cai numa fronteira de caractere
pub fn fronteira(texto: &str, n: usize) -> usize {
    let mut i = n.min(texto.len());
    while !texto.is_char_boundary(i) {
        i -= 1;
    }
    i
}
// #endregion

// #region Typosquat
// O nome parece um popular trocado por uma letra? Devolve o popular imitado.
pub fn typosquat(nome: &str, populares: &[&'static str]) -> Option<&'static str> {
    let n = nome.to_lowercase();
    if n.len() < 4 || n.starts_with('@') || populares.iter().any(|p| *p == n) || PARECIDOS_LEGITIMOS.contains(&n.as_str()) {
        return None;
    }
    let sem = |s: &str| s.replace(['-', '_', '.'], "");
    for p in populares {
        if p.len() < 4 {
            continue;
        }
        if sem(&n) == sem(p) || distancia(&n, p) == 1 || troca_vizinhas(&n, p) {
            return Some(p);
        }
    }
    None
}

// Distância de edição (Levenshtein), parando cedo acima de 2
fn distancia(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    if a.len().abs_diff(b.len()) > 2 {
        return 3;
    }
    let mut ant: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut atual = vec![i; b.len() + 1];
        for j in 1..=b.len() {
            let custo = usize::from(a[i - 1] != b[j - 1]);
            atual[j] = (ant[j] + 1).min(atual[j - 1] + 1).min(ant[j - 1] + custo);
        }
        ant = atual;
    }
    ant[b.len()]
}

// Duas letras vizinhas trocadas ("raect" no lugar de "react")
fn troca_vizinhas(a: &str, b: &str) -> bool {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    if a.len() != b.len() {
        return false;
    }
    let dif: Vec<usize> = (0..a.len()).filter(|&i| a[i] != b[i]).collect();
    dif.len() == 2 && dif[1] == dif[0] + 1 && a[dif[0]] == b[dif[1]] && a[dif[1]] == b[dif[0]]
}
// #endregion
