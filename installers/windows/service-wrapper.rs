use std::ffi::OsString;
use std::time::Duration;
use windows_service::{
    define_windows_service,
    service::{
        ServiceControl, ServiceControlAccept, ServiceExitCode, ServiceState, ServiceStatus,
        ServiceType,
    },
    service_control_handler::{self, ServiceControlHandlerResult},
    service_dispatcher, Result,
};
use tokio::runtime::Runtime;
use std::sync::mpsc;
use std::thread;
use std::process::Command;

const SERVICE_NAME: &str = "BermudaDB";
const SERVICE_TYPE: ServiceType = ServiceType::OWN_PROCESS;

define_windows_service!(ffi_service_main, bermuda_service_main);

fn main() -> Result<()> {
    service_dispatcher::start(SERVICE_NAME, ffi_service_main)?;
    Ok(())
}

fn bermuda_service_main(_arguments: Vec<OsString>) {
    if let Err(_e) = run_service() {
        // Log error or handle appropriately
    }
}

fn run_service() -> Result<()> {
    let (shutdown_tx, shutdown_rx) = mpsc::channel();

    let event_handler = move |control_event| -> ServiceControlHandlerResult {
        match control_event {
            ServiceControl::Stop => {
                shutdown_tx.send(()).unwrap();
                ServiceControlHandlerResult::NoError
            }
            ServiceControl::Interrogate => ServiceControlHandlerResult::NoError,
            _ => ServiceControlHandlerResult::NotImplemented,
        }
    };

    let status_handle = service_control_handler::register(SERVICE_NAME, event_handler)?;

    status_handle.set_service_status(ServiceStatus {
        service_type: SERVICE_TYPE,
        current_state: ServiceState::Running,
        controls_accepted: ServiceControlAccept::STOP,
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: Duration::default(),
    })?;

    // Create a separate thread for the Bermuda DB server
    let server_handle = thread::spawn(|| {
        let rt = Runtime::new().unwrap();
        rt.block_on(async {
            // Get installation directory from environment or registry
            let install_dir = std::env::var("BERMUDA_DB_HOME")
                .unwrap_or_else(|_| r"C:\Program Files\Bermuda DB".to_string());
            
            let data_dir = std::env::var("BERMUDA_DB_DATA")
                .unwrap_or_else(|_| format!(r"{}\data", install_dir));

            // Start Bermuda DB server process
            let mut cmd = Command::new(format!(r"{}\bermuda-db.exe", install_dir));
            cmd.args(&[
                "--data-dir", &data_dir,
                "--port", "27017",
                "--memory-limit", "2GB",
                "--compression", "lz4",
                "--log-level", "info"
            ]);

            match cmd.spawn() {
                Ok(mut child) => {
                    loop {
                        // Check if process is still running
                        match child.try_wait() {
                            Ok(Some(_)) => break, // Process exited
                            Ok(None) => {
                                // Still running, sleep for a bit
                                tokio::time::sleep(Duration::from_secs(5)).await;
                            }
                            Err(_) => break, // Error occurred
                        }
                    }
                }
                Err(_) => {
                    // Failed to start process
                }
            }
        });
    });

    // Wait for shutdown signal
    let _ = shutdown_rx.recv();

    // Signal the server to stop gracefully
    // In a real implementation, you'd want to send a graceful shutdown signal

    status_handle.set_service_status(ServiceStatus {
        service_type: SERVICE_TYPE,
        current_state: ServiceState::StopPending,
        controls_accepted: ServiceControlAccept::empty(),
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: Duration::from_secs(30),
    })?;

    // Wait for server thread to finish
    let _ = server_handle.join();

    status_handle.set_service_status(ServiceStatus {
        service_type: SERVICE_TYPE,
        current_state: ServiceState::Stopped,
        controls_accepted: ServiceControlAccept::empty(),
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: Duration::default(),
    })?;

    Ok(())
}