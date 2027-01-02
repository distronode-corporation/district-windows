// SPDX-FileCopyrightText: Distronode Corporation
//
// SPDX-License-Identifier: Apache-2.0

//! Where a crash report goes: to the address the app was built with, and to no
//! other. Both servers are on this computer, and the second one counts who
//! connects to it. In a file of its own, so in a process of its own: turning
//! reports on installs a panic handler.

use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::Duration;

use district_ffi::{
    CrashConsent, CrashSettings, CrashStatus, crash_reports_apply, crash_reports_flush,
};

/// A server on this computer that answers every request with `answer` and
/// hands each request's body on.
fn server(answer: String) -> (SocketAddr, Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let (bodies, received) = channel();
    thread::spawn(move || {
        for connection in listener.incoming() {
            let body = read_body(&connection.unwrap(), &answer);
            if bodies.send(body).is_err() {
                return;
            }
        }
    });
    (address, received)
}

/// Reads one request from `connection`, answers it and returns its body.
fn read_body(connection: &TcpStream, answer: &str) -> String {
    let mut reader = BufReader::new(connection);
    let mut length = 0;
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        let Some((name, value)) = line.split_once(':') else {
            if line.trim().is_empty() {
                break;
            }
            continue;
        };
        if name.eq_ignore_ascii_case("content-length") {
            length = value.trim().parse().unwrap();
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).unwrap();
    let mut writer = connection;
    writer.write_all(answer.as_bytes()).unwrap();
    String::from_utf8(body).unwrap()
}

#[test]
fn a_report_goes_only_to_the_address_the_app_was_built_with() {
    for status in [302, 307, 308] {
        let (second, seen_by_second) =
            server("HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_owned());
        let (first, seen_by_first) = server(format!(
            "HTTP/1.1 {status} Elsewhere\r\nLocation: http://{second}/api/42/envelope/\r\n\
             Content-Length: 0\r\nConnection: close\r\n\r\n"
        ));
        let settings = CrashSettings {
            dsn: Some(format!("http://publickey@{first}/42")),
            release: "com.distronode.DistrictAI@3.6.1+0123456789ab".to_owned(),
            environment: "production".to_owned(),
        };
        assert_eq!(
            crash_reports_apply(settings.clone(), CrashConsent::Granted),
            Ok(CrashStatus::On)
        );

        thread::spawn(|| panic!("the panic this test reports"))
            .join()
            .unwrap_err();
        assert!(crash_reports_flush(5_000), "the report was not sent");

        let report = seen_by_first
            .recv_timeout(Duration::from_secs(5))
            .expect("the first address gets the report");
        assert!(report.contains("the panic this test reports"), "{report}");
        assert!(
            seen_by_second
                .recv_timeout(Duration::from_millis(500))
                .is_err(),
            "a second address was sent something after a {status}"
        );
        assert_eq!(
            crash_reports_apply(settings, CrashConsent::Denied),
            Ok(CrashStatus::OffNoConsent)
        );
    }
}
