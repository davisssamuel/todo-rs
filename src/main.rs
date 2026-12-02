use sqlite::{Connection, State};

const PROG_NAME: &str = "todo";

enum Subcmd {
    Add,
    Remove,
    Edit,
    List,
}

impl Subcmd {
    const fn usage(self) -> &'static str {
        match self {
            Self::Add => "add <DESCRIPTION>",
            Self::Remove => "remove <NUMBER>",
            Self::Edit => "edit <NUMBER> <DESCRIPTION>",
            Self::List => "list",
        }
    }
}

fn main() {
    let mut path = std::env::home_dir().expect("Could not determine home directory");

    // Splitting these *should* ensure it works on both Windows and Linux
    path.push(".todo");
    path.push("list.db");

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("Failed to create .todo directory");
    }

    let conn = sqlite::open(&path).expect("Failed to open SQLite database");
    let query = "CREATE TABLE IF NOT EXISTS tasks (id INTEGER PRIMARY KEY, task TEXT)";
    conn.execute(query).unwrap();

    let args = std::env::args();
    let args: Vec<String> = args.skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();

    match args.as_slice() {
        ["help" | "--help" | "-h"] => print_usage(0, None),

        ["list" | "ls"] => list_tasks(&conn),
        ["list" | "ls", "help" | "--help" | "-h"] => print_usage(0, Some(Subcmd::List)),
        ["list" | "ls", ..] => fail(Some(Subcmd::List), "`list` takes no arguments"),

        ["add", "help" | "--help" | "-h"] => print_usage(0, Some(Subcmd::Add)),
        ["add", desc] => add_task(&conn, desc),
        ["add", ..] => fail(Some(Subcmd::Add), "must provide task description to `add`"),

        ["remove", "help" | "--help" | "-h"] => print_usage(0, Some(Subcmd::Remove)),
        ["remove", num] => remove_task(&conn, parse_pos(num)),
        ["remove", ..] => fail(Some(Subcmd::Remove), "must provide task number to `remove`"),

        ["edit", "help" | "--help" | "-h"] => print_usage(0, Some(Subcmd::Edit)),
        ["edit", num, desc] => edit_task(&conn, parse_pos(num), desc),
        ["edit", ..] => fail(Some(Subcmd::Edit), "must provide task number and description to `edit`"),

        [subcmd, ..] => fail(None, &format!("unknown subcommand `{subcmd}`")),
        _ => print_usage(1, None),
    }
}

fn fail(subcmd: Option<Subcmd>, msg: &str) -> ! {
    eprintln!("Error: {msg}");
    print_usage(1, subcmd);
}

fn print_usage(code: i32, subcmd: Option<Subcmd>) -> ! {
    let usage = subcmd.map_or("<add|remove|edit|list|help>", Subcmd::usage);
    if code != 0 {
        eprintln!("Usage: {PROG_NAME} {usage}");
    } else {
        println!("Usage: {PROG_NAME} {usage}");
    }
    std::process::exit(code);
}

fn parse_pos(s: &str) -> i64 {
    match s.parse::<i64>() {
        Ok(n) if n > 0 => n,
        _ => {
            eprintln!("Error: '{s}' is not a valid task number");
            std::process::exit(1);
        }
    }
}

fn add_task(conn: &Connection, task: &str) {
    let query = "INSERT INTO tasks (task) VALUES (:task)";
    let mut statement = conn.prepare(query).unwrap();
    statement.bind((":task", task)).unwrap();
    statement.next().unwrap();

    let mut statement = conn.prepare("SELECT COUNT(*) FROM tasks").unwrap();
    if statement.next().unwrap() == State::Row {
        let count: i64 = statement.read(0).unwrap();
        println!(" {count}. {task}")
    }
}

fn remove_task(conn: &Connection, pos: i64) {
    let query = "
        DELETE FROM tasks
        WHERE id = (SELECT id FROM tasks ORDER BY id ASC LIMIT 1 OFFSET :offset)
        RETURNING task
    ";

    let mut statement = conn.prepare(query).unwrap();
    statement.bind((":offset", pos - 1)).unwrap();

    match statement.next().unwrap() {
        State::Row => {
            let task: String = statement.read("task").unwrap();
            println!("Deleted: {pos}. {task}")
        }
        State::Done => println!("No tasks found with number: {pos}"),
    }
}

fn edit_task(conn: &Connection, pos: i64, task: &str) {
    if pos < 1 {
        println!("No task found with number: {pos}");
        return;
    }

    let query = "
        UPDATE tasks
        SET task = (:task)
        WHERE id = (SELECT id FROM tasks ORDER by id ASC LIMIT 1 OFFSET :offset)
        RETURNING task
    ";

    let mut statement = conn.prepare(query).unwrap();
    statement.bind((":task", task)).unwrap();
    statement.bind((":offset", pos - 1)).unwrap();

    match statement.next().unwrap() {
        State::Row => {
            let updated: String = statement.read("task").unwrap();
            println!("Updated: {pos}. {updated}");
        }
        State::Done => println!("No task found with number: {pos}"),
    }
}

fn list_tasks(conn: &Connection) {
    let query = "SELECT task FROM tasks ORDER BY id ASC";
    let mut statement = conn.prepare(query).unwrap();
    let mut index = 1;

    while let Ok(State::Row) = statement.next() {
        let task: String = statement.read("task").unwrap();
        println!(" {index}. {task}");
        index += 1;
    }
}
