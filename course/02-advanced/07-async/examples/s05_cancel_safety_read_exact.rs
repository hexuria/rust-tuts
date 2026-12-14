// Lesson section 5: Concurrency with join, spawn and select
// Not a block from the lesson text: a deterministic demo of cancellation
// safety. The same 4 bytes are read twice through an in-memory pipe
// (tokio::io::duplex), while a second select! branch fires in the middle.
// read_exact, recreated on each loop iteration, loses the bytes it had
// already read when it is dropped; read into a buffer that outlives the
// loop keeps them.

use tokio::io::{AsyncReadExt, AsyncWriteExt, DuplexStream, duplex};
use tokio::sync::mpsc;

// Writes "ab", sends a tick, waits until the reader has handled the tick,
// then writes "cd" and closes the pipe.
fn start_writer() -> (DuplexStream, mpsc::Receiver<()>, mpsc::Sender<()>) {
    let (mut writer, reader) = duplex(64);
    let (tick_tx, tick_rx) = mpsc::channel(1);
    let (ack_tx, mut ack_rx) = mpsc::channel(1);
    tokio::spawn(async move {
        writer.write_all(b"ab").await.unwrap();
        tick_tx.send(()).await.unwrap();
        ack_rx.recv().await;
        writer.write_all(b"cd").await.unwrap();
    }); // writer dropped here: the reader sees end of file
    (reader, tick_rx, ack_tx)
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    // Not cancel safe: a fresh read_exact future on each iteration.
    let (mut reader, mut tick, ack) = start_writer();
    loop {
        let mut buf = [0u8; 4];
        tokio::select! {
            biased;
            r = reader.read_exact(&mut buf) => {
                match r {
                    Ok(_) => println!("read_exact: {:?}", std::str::from_utf8(&buf).unwrap()),
                    Err(e) => println!("read_exact: error: {e}"),
                }
                break;
            }
            Some(()) = tick.recv() => {
                println!("read_exact: tick won, the partial read was dropped");
                ack.send(()).await.unwrap();
            }
        }
    }

    // Cancel safe: AsyncReadExt::read, with the buffer outside the loop.
    let (mut reader, mut tick, ack) = start_writer();
    let mut got = Vec::new();
    let mut chunk = [0u8; 4];
    while got.len() < 4 {
        tokio::select! {
            biased;
            r = reader.read(&mut chunk) => match r.unwrap() {
                0 => break, // end of file
                n => got.extend_from_slice(&chunk[..n]),
            },
            Some(()) = tick.recv() => {
                println!("read: tick won, kept {:?} so far", std::str::from_utf8(&got).unwrap());
                ack.send(()).await.unwrap();
            }
        }
    }
    println!("read: {:?}", std::str::from_utf8(&got).unwrap());
}

// expect-stdout:
// read_exact: tick won, the partial read was dropped
// read_exact: error: early eof
// read: tick won, kept "ab" so far
// read: "abcd"
