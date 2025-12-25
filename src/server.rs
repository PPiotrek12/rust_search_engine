use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::thread;

use anyhow::Context;
use tiny_http::{Header, Response, Server};
use url::form_urlencoded;

use crate::search::search;
use crate::types::SearchEngine;

pub fn run_tcp(engine: Arc<SearchEngine>) -> anyhow::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:7878").context("binding TCP listener")?;

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let engine_clone = Arc::clone(&engine);
                thread::spawn(move || {
                    if let Err(err) = handle_client(stream, engine_clone) {
                        eprintln!("Client handler error: {err:?}");
                    }
                });
            }
            Err(err) => eprintln!("Connection failed: {err:?}"),
        }
    }

    Ok(())
}

fn handle_client(mut stream: TcpStream, engine: Arc<SearchEngine>) -> anyhow::Result<()> {
    let peer = stream.peer_addr().ok();
    let mut reader = BufReader::new(stream.try_clone()?);

    writeln!(stream, "Welcome to the mini Rust search engine!")?;
    writeln!(stream, "Type your query and press Enter. Empty line to quit.")?;
    stream.flush()?;

    let mut line = String::new();
    loop {
        line.clear();
        let bytes = reader.read_line(&mut line)?;
        if bytes == 0 || line.trim().is_empty() {
            break;
        }

        let results = search(&engine, &line, 5);
        if results.is_empty() {
            writeln!(stream, "No matches. Try another query.")?;
            stream.flush()?;
            continue;
        }

        writeln!(stream, "Top results (score: matches):")?;
        for r in results {
            if let Some(doc) = engine.documents.iter().find(|d| d.id == r.doc_id) {
                writeln!(stream, "- [{}] {} (score {})", doc.id, doc.title, r.score)?;
                writeln!(stream, "  {}", doc.url)?;
                writeln!(stream, "  ...{}...", r.snippet.replace('\n', " "))?;
            }
        }
        stream.flush()?;
    }

    if let Some(addr) = peer {
        println!("Client {} disconnected", addr);
    }
    Ok(())
}

pub fn run_http(engine: Arc<SearchEngine>) -> anyhow::Result<()> {
    let server = Server::http("0.0.0.0:8080")
        .map_err(|e| anyhow::anyhow!("binding HTTP server: {e}"))?;
    for request in server.incoming_requests() {
        let engine = Arc::clone(&engine);
        thread::spawn(move || {
            if let Err(err) = handle_http(request, engine) {
                eprintln!("HTTP handler error: {err:?}");
            }
        });
    }
    Ok(())
}

fn handle_http(request: tiny_http::Request, engine: Arc<SearchEngine>) -> anyhow::Result<()> {
    let url = request.url();
    let query = if let Some(idx) = url.find('?') {
        &url[idx + 1..]
    } else {
        ""
    };

    let mut q_value = String::new();
    for (k, v) in form_urlencoded::parse(query.as_bytes()) {
        if k == "q" {
            q_value = v.into_owned();
            break;
        }
    }

    let body = render_page(&engine, &q_value);
    let header = Header::from_bytes(b"Content-Type", b"text/html; charset=utf-8").unwrap();
    let response = Response::from_string(body).with_header(header);
    request.respond(response)?;
    Ok(())
}

fn render_page(engine: &SearchEngine, query: &str) -> String {
    let mut html = String::from("<html><head><title>Mini Rust Search</title><style>body{font-family:Arial,sans-serif;margin:2rem;background:#f7f8fa;} .wrap{max-width:880px;margin:0 auto;background:#fff;padding:1.5rem 2rem;border-radius:8px;box-shadow:0 10px 30px rgba(0,0,0,0.08);}h1{margin-top:0;}form{margin:1rem 0 1.5rem 0;display:flex;gap:0.5rem;}input[type=text]{flex:1;min-width:320px;padding:0.55rem;border:1px solid #d0d7de;border-radius:6px;}button{padding:0.55rem 0.95rem;border:1px solid #d0d7de;border-radius:6px;background:#0f62fe;color:#fff;cursor:pointer;}button:hover{background:#0c4ecd;}ul{list-style:none;padding:0;}li{margin:0 0 1.2rem 0;}small{color:#555;}code{background:#f5f5f5;padding:0.1rem 0.2rem;border-radius:3px;}</style></head><body><div class='wrap'>");
    html.push_str("<h1>Mini Rust Search</h1>");
    html.push_str("<form method='GET' action='/'><input type='text' name='q' placeholder='Szukaj...' aria-label='zapytanie' /> <button type='submit'>Szukaj</button></form>");

    if !query.trim().is_empty() {
        let results = search(engine, query, 10);
        html.push_str(&format!("<p>Zapytanie: <code>{}</code> — znaleziono {} wyników</p>", escape_html(query), results.len()));
        html.push_str("<ul>");
        for r in results {
            if let Some(doc) = engine.documents.iter().find(|d| d.id == r.doc_id) {
                html.push_str("<li>");
                html.push_str(&format!("<div><strong><a href=\"{}\" target=\"_blank\">{}</a></strong></div>", escape_html(&doc.url), escape_html(&doc.title)));
                html.push_str(&format!("<div><small>{}</small></div>", escape_html(&doc.url)));
                html.push_str(&format!("<div>{}...</div>", escape_html(&r.snippet)));
                html.push_str(&format!("<div><small>score: {}</small></div>", r.score));
                html.push_str("</li>");
            }
        }
        html.push_str("</ul>");
    } else {
        html.push_str("<p><small>Podaj zapytanie, żeby przeszukać zindeksowane strony.</small></p>");
    }

    html.push_str("</div></body></html>");
    html
}

fn escape_html(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
