use std::time::Duration;
use tokio::io::{AsyncWriteExt, BufWriter};
use tokio::net::TcpStream;
use crate::error::AppError;
use crate::dccex::commands::format_function_command;

pub struct DccExConnection {
    stream: BufWriter<TcpStream>,
}

impl DccExConnection {
    pub async fn connect(host: &str, port: u16) -> Result<Self, AppError> {
        let stream = tokio::time::timeout(
            Duration::from_secs(1),
            TcpStream::connect((host, port))
        )
        .await
        .map_err(|_| AppError::Connection("Connection timeout".to_string()))?
        .map_err(|e| AppError::Connection(format!("Failed to connect: {}", e)))?;

        let buffered_stream = BufWriter::new(stream);
        
        Ok(DccExConnection {
            stream: buffered_stream,
        })
    }

    pub async fn send_function_command(
        &mut self,
        addr: &str,
        func: &str,
        state: &str,
    ) -> Result<(), AppError> {
        let command = format_function_command(addr, func, state);
        
        tracing::debug!("Sending command to DCC-EX: {}", command);
        
        self.stream.write_all(command.as_bytes()).await?;
        self.stream.write_all(b"\r\n").await?;
        
        tokio::time::timeout(
            Duration::from_secs(1),
            self.stream.flush()
        )
        .await
        .map_err(|_| AppError::Connection("Write timeout".to_string()))?
        .map_err(|e| AppError::Connection(format!("Write error: {}", e)))?;
        
        Ok(())
    }

    pub async fn ping(&mut self) -> Result<(), AppError> {
        let ping_cmd = "<1>";
        
        self.stream.write_all(ping_cmd.as_bytes()).await?;
        self.stream.write_all(b"\r\n").await?;
        
        tokio::time::timeout(
            Duration::from_secs(1),
            self.stream.flush()
        )
        .await
        .map_err(|_| AppError::Connection("Ping timeout".to_string()))?
        .map_err(|e| AppError::Connection(format!("Ping error: {}", e)))?;
        
        Ok(())
    }
}