/// They have signed in with one that is not the one of the last time, or that may not be used here: only another one helps.
fn other_account(why: &str) -> bool {
    ["另一个账号", "不支持在第三方程序中使用订阅"].iter().any(|w| why.contains(w))
}

/// What came of a try. `bad`: the line that is to blame, if it is one of them.
fn tested(ok: bool, text: &str, bad: &str) -> Value {
    json!({"say": "tested", "ok": ok, "text": text, "bad": bad})
}

/// The models a service of the user's own says it has. Empty: it does not say, or does not answer.
async fn offered(app: &App, side: Side, id: &str, url: &str, key: &str) -> Vec<offers::Offer> {
    let (Ok(key), Ok(http)) = (app.accounts().key_for(id, url, key), crate::vision::client()) else { return vec![] };
    let auth = key.map(Auth::Key);
    match side {
        Side::Work => probe::offers(&http, url, auth.as_ref()).await,
        Side::Hear => hearing::offers(&http, url, auth.as_ref()).await,
    }
}

/// Ask the services of the user's own what they call the models that are used there: the same id may be a newer version than the last time.
/// Those whose ids say everything are not asked again. Returns whether there is something new.
async fn called_anew(app: &App) -> bool {
    let Ok(http) = crate::vision::client() else { return false };
    let mut new = false;
    for x in services(app).as_array().into_iter().flatten() {
        let s = |k: &str| x[k].as_str().unwrap_or_default();
        let models: Vec<&str> = [s("work"), s("hear")].into_iter().filter(|m| !m.is_empty() && offers::kept(s("url"), m).is_none_or(|full| !full.is_empty())).collect();
        if models.is_empty() {
            continue;
        }
        let Ok(key) = app.accounts().key_for(s("id"), s("url"), "") else { continue };
        for o in offers::all(&http, s("url"), key.map(Auth::Key).as_ref()).await.iter().filter(|o| models.contains(&o.id.as_str())) {
            if offers::kept(s("url"), &o.id).as_ref() != Some(&o.full) {
                new |= offers::keep(s("url"), &o.id, &o.full).is_ok();
            }
        }
    }
    new
}

/// Try a service of the user's own: a few small questions, and what comes of them in one sentence.
async fn tried(app: &App, side: Side, id: &str, url: &str, key: &str, model: &str) -> Value {
    let key = match app.accounts().key_for(id, url, key) {
        Ok(k) => k,
        Err(why) => return tested(false, &why, "key"),
    };
    let auth = key.map(Auth::Key);
    let http = match crate::vision::client() {
        Ok(h) => h,
        Err(e) => return tested(false, &format!("{e:#}"), ""),
    };
    // kept as soon as it is known: whoever uses this address and this model later need not find out again
    let done = match side {
        Side::Work => probe::probe(&http, url, model, auth.as_ref(), |_| {}).await.map(|f| (f.text(), probe::keep(&f, url, model))),
        Side::Hear => hearing::probe(&http, url, model, auth.as_ref()).await.map(|h| (h.text(), hearing::keep(&h, url, model))),
    };
    match done {
        Ok((text, Ok(()))) => tested(true, &text, ""),
        Ok((_, Err(e))) => tested(false, &format!("{e:#}"), ""),
        Err(why) => tested(false, &why.text(), why.field()),
    }
}

/// Why a sign-in did not work, short enough for the one line there is for it. `why`: everything that is known about it.
fn why_not(why: &str) -> String {
    let known = [
        ("另一个账号", "这不是上次登录的账号。要换成它，请选择「换个账号」", "This is not the account you used last time. To change to it, use another account"),
        ("不支持在第三方程序中使用订阅", "这个账号或工作区不能在其他程序里使用订阅。\n可以找管理员开通，或者换个账号", "The plan of this account or workspace can’t be used in other apps.\nAsk its admin, or use another account"),
        ("等待登录超时", "等了太久没有登录，请再试一次", "It took too long, please try again"),
        ("授权被拒绝", "你在网页上没有同意授权", "Access was not allowed in the browser"),
        ("未授权使用订阅", "没有同意使用订阅，请重新登录并同意", "Please sign in again and allow the use of the plan"),
        ("unsupported_country", "OpenAI 不支持当前网络所在的地区", "OpenAI does not support the region you are in"),
        ("无法连接登录服务", "连不上登录服务，请检查网络或代理", "No connection, check the network or the proxy"),
        ("无法获取登录服务的公钥", "连不上登录服务，请检查网络或代理", "No connection, check the network or the proxy"),
        ("另一个进程占用", "另一个 SayHand 正在登录", "Another SayHand is signing in"),
        ("无法监听本地端口", "本机收不到登录结果，可能被安全软件拦住", "The result can’t be received, security software may block it"),
        ("无法写入", "登录信息无法保存到这台电脑", "The sign-in can’t be saved on this PC"),
        ("无法读取", "这台电脑上的登录信息无法读取", "The sign-in saved on this PC can’t be read"),
        ("登录结果", "登录结果没有通过检查，请再试一次", "The result could not be verified, please try again"),
        ("登录服务返回", "登录结果没有通过检查，请再试一次", "The result could not be verified, please try again"),
    ];
    if let Some(k) = known.iter().find(|k| why.contains(k.0)) {
        return t(k.1, k.2).into();
    }
    // a code tells those who help more than nothing
    let after = |what: &str| why.split_once(what).map(|(_, s)| s.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').take(26).collect::<String>()).filter(|s| !s.is_empty());
    match (after("HTTP "), after("登录失败：")) {
        (Some(code), _) | (_, Some(code)) => format!("{}{code}{}", t("OpenAI 没有接受登录（", "OpenAI refused the sign-in ("), t("）", ")")),
        _ => t("登录失败，请再试一次", "Sign-in failed, please try again").into(),
    }
}

/// Everything the page shows.
fn state_of(app: &App, mics: &[String]) -> Value {
    let mut s = app.accounts().state(mics);
    s["first"] = app.guiding().into();
    s["page"] = (*WANTED.lock().unwrap()).into();
    s["services"] = more(app, s["services"].take());
    s
}

fn services(app: &App) -> Value {
    more(app, app.accounts().state(&[])["services"].take())
}

/// What the page shows of the services besides what is in the settings.
fn more(app: &App, mut services: Value) -> Value {
    for x in services.as_array_mut().into_iter().flatten() {
        let full = |side: &str| offers::kept(x["url"].as_str().unwrap_or_default(), x[side].as_str().unwrap_or_default()).unwrap_or_default();
        let full = json!({"work": full("work"), "hear": full("hear")});
        x["after"] = app.accounts().after(x["id"].as_str().unwrap_or_default());
        x["full"] = full;
    }
    services
}

/// The same name twice is of no use: the settings know them by their names.
fn names(all: impl Iterator<Item = String>) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for n in all {
        if !out.contains(&n) {
            out.push(n);
        }
    }
    out
}

fn connected(app: &App, mics: &[String], side: Side, who: Who, first: bool) -> Value {
    if first {
        app.first_account();
    }
    app.changed(false);
    json!({"say": "connected", "side": side.name(), "who": who.name(), "state": state_of(app, mics)})
}
