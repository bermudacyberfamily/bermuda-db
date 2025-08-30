use bermuda_db::{BermudaConfig, create_database, network::start_server};
use clap::{Arg, Command};
use tracing::{info, error};
use tracing_subscriber;
use std::path::Path;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::fmt::init();
    
    let matches = Command::new("bermuda-db")
        .version("1.0.0")
        .author("Bermuda Family")
        .about("🏖️  Bermuda DB - The ultimate document database")
        .arg(
            Arg::new("data-dir")
                .long("data-dir")
                .short('d')
                .value_name("PATH")
                .help("Directory to store database files")
                .default_value("./bermuda_data")
        )
        .arg(
            Arg::new("port")
                .long("port")
                .short('p')
                .value_name("PORT")
                .help("Port to listen on")
                .default_value("27018")
        )
        .arg(
            Arg::new("max-memory")
                .long("max-memory")
                .value_name("BYTES")
                .help("Maximum memory usage in bytes")
                .default_value("1073741824") // 1GB
        )
        .arg(
            Arg::new("cache-size")
                .long("cache-size")
                .value_name("BYTES")
                .help("Buffer pool cache size in bytes")
                .default_value("104857600") // 100MB
        )
        .arg(
            Arg::new("compression")
                .long("compression")
                .action(clap::ArgAction::SetFalse)
                .help("Enable compression (default: true)")
        )
        .arg(
            Arg::new("threads")
                .long("threads")
                .short('t')
                .value_name("COUNT")
                .help("Number of worker threads")
        )
        .get_matches();
    
    let data_dir = matches.get_one::<String>("data-dir").unwrap();
    let port: u16 = matches.get_one::<String>("port").unwrap().parse()?;
    let max_memory: usize = matches.get_one::<String>("max-memory").unwrap().parse()?;
    let cache_size: usize = matches.get_one::<String>("cache-size").unwrap().parse()?;
    let compression_enabled = matches.get_flag("compression");
    
    let thread_pool_size = if let Some(threads) = matches.get_one::<String>("threads") {
        threads.parse()?
    } else {
        num_cpus::get()
    };
    
    let config = BermudaConfig {
        data_dir: data_dir.clone(),
        max_memory_usage: max_memory,
        compression_enabled,
        cache_size,
        thread_pool_size,
        max_connections: 1000,
        port,
    };
    
    info!("🏖️  Starting Bermuda DB...");
    info!("📂 Data directory: {}", data_dir);
    info!("🔌 Port: {}", port);
    info!("💾 Max memory: {} MB", max_memory / 1024 / 1024);
    info!("🗜️  Compression: {}", if compression_enabled { "enabled" } else { "disabled" });
    info!("🧵 Worker threads: {}", thread_pool_size);
    
    // Create the database
    match create_database(Path::new(data_dir), Some(config.clone())).await {
        Ok(db) => {
            info!("✅ Database initialized successfully");
            
            // Start the server
            if let Err(e) = start_server(db, config).await {
                error!("❌ Server failed: {}", e);
                std::process::exit(1);
            }
        }
        Err(e) => {
            error!("❌ Failed to initialize database: {}", e);
            std::process::exit(1);
        }
    }
    
    Ok(())
}