use std::path::Path;
use std::sync::Arc;
use crate::db::Database;
use crate::fetchers::transxchange;
use crate::fetchers::transxchange::transxchange_parser::parse_transxchange;

pub async fn fetch_transxchange(db: Arc<Database>) {
    if Path::new("./tx/should_update").exists() {
        let db2 = Arc::clone(&db);

        let mut parsed_results = Vec::new();

        match transxchange::transxchange::for_each_xml(
            Path::new("./tx/bodds.zip"),
            |name, xml| {
                println!("Processing: {name}");

                match parse_transxchange(&xml) {
                    Ok(ok) => {
                        println!(
                            "Found {} ({}) running {} lines {} trips {} services",
                            ok.0.short_name,
                            ok.0.id,
                            ok.1.len(),
                            ok.2.len(),
                            ok.3.len()
                        );

                        parsed_results.push(ok);
                    }
                    Err(err) => {
                        eprintln!("{:#?}", err);
                    }
                }

                Ok(())
            },
        ) {
            Ok(ok) => ok,
            Err(err) => {
                eprintln!("{:#?}", err);
                return;
            }
        }

        for (operator, lines, journeys, services) in parsed_results {
            match db2.tx_operators.upsert(&operator).await {
                Ok(_) => (),
                Err(err) => {
                    eprintln!("{:#?}", err);
                    continue;
                }
            }

            match db2.tx_lines.upsert_many(&lines).await {
                Ok(_) => (),
                Err(err) => {
                    eprintln!("{:#?}", err);
                }
            }
        }

        let _ = std::fs::remove_file("./tx/should_update");
    }
}