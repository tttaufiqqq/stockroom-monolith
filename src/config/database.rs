use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database
        .add_connection(
            "postgres",
            ConnectionConfig::new("postgres://postgres@127.0.0.1/laravel"),
        )
        .apply_env(env);

    // The application's role may only read and write rows, so migrations connect as the schema owner...
    if let Some(url) = env.get::<String>("MIGRATION_DATABASE_URL") {
        database.add_connection("migrations", ConnectionConfig::new(url));
    }

    database
}
