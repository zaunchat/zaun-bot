//! What a line typed at the `zbot dev` console means.

/// One console line, understood.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Empty: nothing to do.
    Nothing,
    /// Post the text in the current channel (`//text` posts `/text`).
    Say(String),
    /// `/name args`: run a slash command.
    Slash {
        /// The command.
        name: String,
        /// The rest of the line: `value`s in order, or `option:value`.
        args: String,
    },
    /// `#name`: switch channel.
    Channel(String),
    /// `:as NAME`: switch member.
    As(String),
    /// `:click N`: press the Nth button shown.
    Click(usize),
    /// `:select N VALUE...`: choose in the Nth select shown.
    Select(usize, Vec<String>),
    /// `:submit ID=VALUE...`: answer the last modal.
    Submit(Vec<(String, String)>),
    /// `:config KEY=VALUE`: set a bot setting.
    Config(String, String),
    /// `:reload`: rebuild and reload now.
    Reload,
    /// `:commands`: list the slash commands.
    Commands,
    /// `:raw JSON`: send a protocol request as is.
    Raw(String),
    /// `:help`.
    Help,
    /// `:quit`.
    Quit,
}

/// The console's commands, one per line.
macro_rules! console {
    () => {
        "  text            say it in the current channel (//text says /text)
  /cmd args       run a slash command: values in order, or option:value (\"quotes\" keep spaces)
  #channel        switch channel (#general, #moderation, #voice)
  :as tester      switch member (you, tester)
  :click N        press button N of the last message shown
  :select N V...  choose values V in select N
  :submit id=v... answer the last modal
  :config k=v     set a bot setting
  :reload         rebuild and reload now (saving a source file does it too)
  :commands       list the slash commands
  :raw {json}     send a raw dev-protocol request
  :quit           stop (or Ctrl-D)"
    };
}

/// The console's help (`:help`).
pub const HELP: &str = console!();

/// `zbot dev --help`'s closing text.
pub const AFTER_HELP: &str = concat!(
    "Console:\n",
    console!(),
    "\n\nBot replies, embeds and components show as text, buttons and selects numbered \
     [N …]; the bot's log lines are dimmed, crashes red. With --json the dev protocol passes \
     through as is (see `zaun-host help`): requests say, command, click, submit, reload, \
     config, commands, quit; output lines ready, event, log, crash, file, reply."
);

/// Splits `s` into words; `\"…\"` keeps spaces.
pub fn words(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut word = String::new();
    let (mut quoted, mut started) = (false, false);
    for c in s.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                started = true;
            }
            c if c.is_whitespace() && !quoted => {
                if started {
                    out.push(std::mem::take(&mut word));
                }
                started = false;
            }
            c => {
                word.push(c);
                started = true;
            }
        }
    }
    if started {
        out.push(word);
    }
    out
}

fn pairs(rest: &str) -> Result<Vec<(String, String)>, String> {
    words(rest)
        .into_iter()
        .map(|w| match w.split_once('=') {
            Some((k, v)) if !k.is_empty() => Ok((k.to_owned(), v.to_owned())),
            _ => Err(format!("{w:?}: expected KEY=VALUE")),
        })
        .collect()
}

fn number(word: Option<&str>, what: &str) -> Result<usize, String> {
    word.and_then(|w| w.parse().ok())
        .filter(|n| *n > 0)
        .ok_or_else(|| format!("{what} needs a number from 1, as shown in [N …]"))
}

/// Parses one console line.
///
/// # Errors
/// Why a `:` command is malformed or unknown.
pub fn parse(line: &str) -> Result<Action, String> {
    let line = line.trim();
    if line.is_empty() {
        return Ok(Action::Nothing);
    }
    if let Some(text) = line.strip_prefix("//") {
        return Ok(Action::Say(format!("/{text}")));
    }
    if let Some(cmd) = line.strip_prefix('/') {
        let (name, args) = cmd.split_once(char::is_whitespace).unwrap_or((cmd, ""));
        if name.is_empty() {
            return Err("a slash command needs a name: /ping".to_owned());
        }
        return Ok(Action::Slash {
            name: name.to_owned(),
            args: args.trim().to_owned(),
        });
    }
    if let Some(ch) = line.strip_prefix('#')
        && !ch.is_empty()
        && !ch.contains(char::is_whitespace)
    {
        return Ok(Action::Channel(ch.to_owned()));
    }
    let Some(meta) = line.strip_prefix(':') else {
        return Ok(Action::Say(line.to_owned()));
    };
    let (cmd, rest) = meta.split_once(char::is_whitespace).unwrap_or((meta, ""));
    let rest = rest.trim();
    let mut ws = rest.split_whitespace();
    Ok(match cmd {
        "as" => Action::As(
            ws.next()
                .ok_or(":as needs a member: you or tester")?
                .to_owned(),
        ),
        "click" => Action::Click(number(ws.next(), ":click")?),
        "select" => {
            let n = number(ws.next(), ":select")?;
            Action::Select(n, ws.map(str::to_owned).collect())
        }
        "submit" => Action::Submit(pairs(rest)?),
        "config" => match pairs(rest)?.as_slice() {
            [(k, v)] => Action::Config(k.clone(), v.clone()),
            _ => return Err(":config takes one KEY=VALUE".to_owned()),
        },
        "reload" | "r" => Action::Reload,
        "commands" => Action::Commands,
        "raw" => Action::Raw(rest.to_owned()),
        "help" | "h" | "?" => Action::Help,
        "quit" | "q" | "exit" => Action::Quit,
        other => return Err(format!(":{other}: unknown (type :help)")),
    })
}
