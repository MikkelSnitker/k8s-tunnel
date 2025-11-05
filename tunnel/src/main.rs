use std::{collections::HashMap, sync::Arc, time::Duration};

use lib::crd::{Tunnel, TunnelSpec};
use tokio::{io::AsyncReadExt, sync::Mutex};
use tun::{AbstractDevice, AsyncDevice};


#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
 
    
    let mut config = tun::Configuration::default();
        config
            .address("11.0.0.1")
            .netmask((255, 255, 255, 0))
            .destination("11.0.0.0")
            .mtu(1400)
            .platform_config(|config| {
                config.packet_information(true);
                #[cfg(target_os = "macos")]
                config.enable_routing(true);
            })
            .up();

    let dev =tun::create_as_async(&config).expect("Error creating TUN interface");
    println!("TUNNEL CREATED {:?}", dev.tun_name());

    let listener = tokio::net::TcpListener::bind("0.0.0.0:80").await?;
    let sessions = Arc::new(Mutex::new( HashMap::<String,AsyncDevice>::new()));
    loop { 
        let (stream, addr) = listener.accept().await?;
        let sessions = sessions.clone();
        tokio::spawn(async move {
            
            let mut tunnel: lib::Tunnel = stream.into();
            let handle_session = async | session_id |{
                let mut s = sessions.lock().await;

                let session = s.remove(&session_id);
            
                drop(s);
                0
            };
            let a = tunnel.accept(handle_session).await;

            Ok::<(), packet::Error>(())
        });
    }
}
