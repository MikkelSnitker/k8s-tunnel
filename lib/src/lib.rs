use core::task;
use std::io::Write;
use std::marker::PhantomData;
use std::net::Ipv4Addr;
use std::pin::Pin;
use std::pin::pin;
use std::sync::Arc;
use std::task::Context;
use std::task::Poll;
use std::time::Duration;
use packet::Builder;
use packet::Packet;
use tokio::net::TcpStream;

use async_stream::try_stream;
use futures::Stream;
use futures::pin_mut;
use tokio::io::AsyncReadExt;
use tokio::io::AsyncWrite;
use tokio::io::AsyncWriteExt;
use tokio::select;
use tokio::sync::mpsc::UnboundedSender;
use tokio::sync::Mutex;

pub mod crd;
#[derive(Debug)]
pub enum Request {
    Connect(Option<String>),
    Disconnect
}

#[derive(Debug)]
pub enum TunnelError {
    Unexpected(String)
}

#[derive(Debug)]
pub enum Reply {
    Connected(Vec<String>),
    Error(TunnelError)
}

pub struct Tunnel {
    inner: tokio::net::TcpStream
}

impl From<tokio::net::TcpStream> for  Tunnel {
    fn from(value: tokio::net::TcpStream) -> Self {
        Tunnel { inner: value }
    }
}


impl Tunnel {

    async fn send(&mut self, request: Request) -> Result<Reply, std::io::Error> {
    //    self.inner.write(src)

        todo!()
    }

    async fn recv(&mut self) -> Result<Request, std::io::Error> {
        todo!()
    }

    pub async fn start(&mut self, session: &str) -> Result<Vec<String>, TunnelError>  {
        
        let a = self.inner.write(&session.as_bytes()).await;

        Ok(vec![])
    }

    pub async fn accept<F, Fut>(&mut self, handle_session: F)
        where F: Fn(String)->Fut,
        Fut: Future<Output=u8>,
    {
        let a = handle_session("test".into()).await;
    }

    
}

pub async fn accept(stream: impl tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + std::marker::Send + 'static) -> impl tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + std::marker::Send + 'static {
    stream
}

pub async fn connect(stream: impl tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + std::marker::Send + 'static) -> impl tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + std::marker::Send + 'static {
    stream
}

struct S {

}

impl tokio::io::AsyncRead for S {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut tokio::io::ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        todo!()
    }
}
/*
pub async fn pipe(
    dev: tun::AsyncDevice,
    stream: impl tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + std::marker::Send + 'static,
) ->  Result<(), packet::Error> {
    //impl futures::Stream<Item = Result<String, packet::Error>> {
    let (mut read_dev, mut write_dev) = tokio::io::split(dev);
    let (mut read_stream, mut write_stream) = tokio::io::split(stream);
   
    let task_a = tokio::spawn(async move {
            let mut data = Vec::<u8>::new();
            let mut buf = [0u8; 8092];
            while let Ok(len) = read_dev.read(&mut buf).await {
                if len == 0 {
                    break;
                }
                data.extend_from_slice(&buf[..len]);
                while !data.is_empty() {
                    let len = match packet::ip::Packet::new(&data.as_slice()) {
                        Ok(packet::ip::Packet::V4(packet)) => {
                         write_stream.write(packet.as_ref()).await?;
                            packet.length() as usize
                        }
                        Ok(packet::ip::Packet::V6(packet)) => len,
                        Err(packet::Error::SmallBuffer) => break,
                        Err(err) => return Err(err),
                    };
                    data.drain(..len);
                }
            }
            Ok::<(), packet::Error>(())
        });
    
        let task_b =  tokio::spawn(async move {
           let mut data = Vec::<u8>::new();
        let mut buf = [0u8; 8092];
        while let Ok(len) = read_stream.read(&mut buf).await {
            if len == 0 {
               break;

            }

            data.extend_from_slice(&buf[..len]);
            while !data.is_empty() {
                let len = match packet::ip::Packet::new(&data.as_slice()) {
                
                     Ok( packet::ip::Packet::V4(packet)) => {
                        write_dev.write(packet.as_ref()).await;
                        packet.length() as usize
                    },

                    Ok(packet::ip::Packet::V6(packet)) => {
                        len
                    },

                   Err(packet::Error::SmallBuffer) => {
                   
                    break
                    },
                   Err(e)=> panic!("{e}")
                };

                 data.drain(..len);
            }
        }
        });

    tokio::select! {
        x = task_a => {
            ()
        },

        x = task_b => {
            ()
        }
    };
    Ok(())
}

 */
