use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};
use fu_bson::parser::{BsonParser, doc_to_string};
use fu_core::error::FuError;
use fu_parquet::parser::ParquetParser;

#[derive(Parser, Debug)]
#[command(
    name = "fu",
    version,
    about = "Utils to view contents of binary files.",
    author = "Parker Hicks"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// View contents of a BSON file
    #[command(name = "bson")]
    ViewBson(ViewBsonArgs),

    /// View contents of a parquet file
    #[command(name = "parquet", alias = "pq")]
    ViewParquet(ViewParquetArgs),
}

#[derive(Args, Debug)]
struct ViewBsonArgs {
    /// Path to BSON file
    file: PathBuf,

    /// Value that KEY must equal in the matching document
    #[arg(long, short, value_name = "ENTRY", requires = "key")]
    entry: Option<String>,

    /// Field name to match ENTRY against
    #[arg(long, short, value_name = "KEY", requires = "entry")]
    key: Option<String>,

    /// Print only the first N documents (default: all)
    #[arg(short, value_name = "N", conflicts_with = "key")]
    n: Option<usize>,
}

#[derive(Args, Debug)]
struct ViewParquetArgs {
    /// Path to parquet file
    file: PathBuf,

    /// View a slice of the parquet table
    #[arg(long, short, value_name = "VIEW")]
    view: bool,

    /// Row index for which to start the view
    #[arg(long, short, value_name = "START", default_value_t = 0, requires = "view")]
    start: i64,

    /// The number of rows to view
    #[arg(long, short, value_name = "NROWS", default_value_t = 5, requires = "view")]
    n_rows: u32,

    /// Apply to print the columns.
    #[arg(long, value_name = "VIEW-COLUMNS")]
    view_columns: bool,

    /// Column to select
    #[arg(short, long, value_name = "COLUMN")]
    column: Option<String>,

    /// Show unique values of a column
    #[arg(short, long, value_name = "UNIQUE", requires = "column")]
    unique: bool,
}

fn run_view_bson(args: &ViewBsonArgs) -> Result<(), FuError> {
    let parser = BsonParser {
        path: args.file.clone(),
    };

    if args.key.is_some() && args.entry.is_some() {
        let doc = parser.get_document(
            args.key.as_deref().expect("Invalid key type"),
            args.entry.as_deref().expect("Invalid entry type"),
        )?;

        match doc {
            Some(doc) => {
                let doc_str = doc_to_string(&doc)?;
                println!("{}", doc_str)
            },
            None => println!("Document not found"),
        }
    } else {
        for doc in parser.head(args.n)? {
            println!("{}", doc_to_string(&doc)?)
        }
    }

    Ok(())
}

fn run_view_parquet(args: &ViewParquetArgs) -> Result<(), FuError> {
    let parser = ParquetParser {
        path: args.file.clone(),
    };

    if args.view {
        let df = parser.head(args.start, args.n_rows)?;
        println!("{}", df)
    }

    if args.view_columns {
        let schema = parser.get_columns()?;
        for (name, dtype) in schema.iter() {
            println!("{name}: {dtype}")
        }
    }

    if args.unique
        && let Some(column) = args.column.as_deref()
    {
        let unique = parser.get_unique(column)?;
        let values: Vec<String> = unique.iter().map(|v| v.to_string()).collect();
        println!("[{}]", values.join(", "))
    }

    Ok(())
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match &cli.command {
        Command::ViewBson(args) => run_view_bson(args),
        Command::ViewParquet(args) => run_view_parquet(args),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("Error: {err}");
            ExitCode::FAILURE
        },
    }
}
