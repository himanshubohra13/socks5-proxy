
use tokio::{ net::TcpListener };
use tokio::io::{AsyncWriteExt,AsyncReadExt};



#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("127.0.0.1:1080").await.unwrap();
    loop{
        let (mut stream, addr) = listener.accept().await.unwrap();
        // SOCKets Secure v5

        tokio::spawn(async move {

            println!("{:?}",addr);
            let mut header = [0u8; 2];
            stream.read_exact(&mut header).await;
            println!("Client greeting: {:x?}", header);

            // 2. Read the methods list
            let mut methods = vec![0u8; header[1] as usize];
            stream.read_exact(&mut methods).await;
            println!("Methods offered: {:x?}", methods);

            // 3. Respond with [0x05, 0x00]
            stream.write_all(&[0x05, 0x00]).await;
            println!("Sent: [05, 00]");

            // 4. Wait for the Connection Request (the next packet)
            let mut request = [0u8; 4];
            let size = stream.read_exact(&mut request).await.unwrap();
            println!("request: {:x?}",request);

            let domain_len = stream.read_u8().await.unwrap();
            println!("domain len {domain_len}");

            let mut domain_buf = vec![0u8;domain_len as usize];

            stream.read_exact(&mut domain_buf).await.unwrap();
            let host = String::from_utf8(domain_buf).unwrap();

            println!("host: {}",host);

            let port = stream.read_u16().await.unwrap();

            println!("port: {port}");

            let mut upstream = tokio::net::TcpStream::connect((host,port)).await.unwrap();

            stream.write_all(&[0x05, 0x00, 0x00, 0x01, 0, 0, 0, 0, 0, 0]).await.unwrap();
            // let (mut client_read, mut client_write) = stream.split();
            // let (mut upstream_read, mut upstream_write) = upstream.split();

            tokio::io::copy_bidirectional(&mut stream, &mut upstream).await.unwrap();
        });
        



    }

    

}
