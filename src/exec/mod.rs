pub mod frame;
pub mod message;

use std::net::{TcpListener, TcpStream};

use sha2::{Digest, Sha256};

use crate::env::{ActKind, Env};
use crate::fault::Fault;
use crate::pbc::{Program, load};
use crate::vm::run_turn;
use frame::{
    ACT, ACTED, DREW, ERROR, EXEC, FrameError, OPEN, RAND, READY, RESULT, SENSE, SENSED, SESSION,
    SUBMIT, read_frame, write_frame,
};
use message::{Acted, Drew, Exec, Open, PROTO, SESSIONS_MAX, Sensed};

#[derive(Debug, PartialEq)]
enum Stop {
    Silent,
    Error(&'static str, &'static str),
}

impl From<std::io::Error> for Stop {
    fn from(_error: std::io::Error) -> Stop {
        Stop::Silent
    }
}

impl From<FrameError> for Stop {
    fn from(error: FrameError) -> Stop {
        match error {
            FrameError::Closed => Stop::Silent,
            FrameError::BadFrame => Stop::Error("bad_frame", "trame invalide"),
        }
    }
}

struct Session {
    id: String,
    program: Program,
}

pub fn serve(address: &str) -> std::io::Result<()> {
    let listener = TcpListener::bind(address)?;
    loop {
        if let Ok((mut stream, _)) = listener.accept() {
            handle_connection(&mut stream);
        }
    }
}

fn handle_connection(stream: &mut TcpStream) {
    if let Err(Stop::Error(code, text)) = run_connection(stream) {
        let _ = write_frame(stream, ERROR, &message::error(code, text));
    }
}

fn run_connection(stream: &mut TcpStream) -> Result<(), Stop> {
    let frame = read_frame(stream)?;
    if frame.kind != OPEN {
        return Err(Stop::Error("unexpected_message", "OPEN attendu"));
    }
    let open: Open = match serde_json::from_slice(&frame.payload) {
        Ok(open) => open,
        Err(_) => return Err(Stop::Error("bad_frame", "JSON invalide")),
    };
    if open.proto != PROTO {
        return Err(Stop::Error("bad_proto", "protocole non géré"));
    }
    write_frame(stream, READY, &message::ready())?;

    let mut sessions: Vec<Session> = Vec::new();
    loop {
        let frame = read_frame(stream)?;
        if frame.kind == SUBMIT {
            submit(stream, &mut sessions, &frame.payload)?;
        } else if frame.kind == EXEC {
            exec(stream, &sessions, &frame.payload)?;
        } else {
            return Err(Stop::Error("unexpected_message", "SUBMIT ou EXEC attendu"));
        }
    }
}

fn submit(stream: &mut TcpStream, sessions: &mut Vec<Session>, bytes: &[u8]) -> Result<(), Stop> {
    let program = match load(bytes) {
        Ok(program) => program,
        Err(_) => return Err(Stop::Error("bad_program", "programme refusé")),
    };
    if sessions.len() == SESSIONS_MAX {
        let text = message::error("too_many_sessions", "trop de sessions");
        write_frame(stream, ERROR, &text)?;
        return Ok(());
    }

    let id = (sessions.len() + 1).to_string();
    let answer = message::session(&id, &sha256_hex(bytes), program.code.len());
    sessions.push(Session { id, program });
    write_frame(stream, SESSION, &answer)?;
    Ok(())
}

fn exec(stream: &mut TcpStream, sessions: &[Session], payload: &[u8]) -> Result<(), Stop> {
    let request: Exec = match serde_json::from_slice(payload) {
        Ok(request) => request,
        Err(_) => return Err(Stop::Error("bad_frame", "JSON invalide")),
    };
    if !message::is_valid_session(&request.session) {
        return Err(Stop::Error("bad_frame", "session mal formée"));
    }
    let index = match sessions
        .iter()
        .position(|session| session.id == request.session)
    {
        Some(index) => index,
        None => {
            let text = message::error("no_such_session", "session inconnue");
            write_frame(stream, ERROR, &text)?;
            return Ok(());
        }
    };
    let mut mem: [i64; 256] = match request.mem.try_into() {
        Ok(mem) => mem,
        Err(_) => return Err(Stop::Error("bad_memory", "mem doit avoir 256 valeurs")),
    };
    if request.budget < 1 || request.budget > 65535 {
        return Err(Stop::Error("bad_budget", "budget hors de 1..=65535"));
    }
    let budget = request.budget as u16;

    let mut env = NetworkEnv { stream, stop: None };
    let turn = run_turn(&sessions[index].program, &mut mem, budget, &mut env);
    if let Some(stop) = env.stop {
        return Err(stop);
    }
    write_frame(stream, RESULT, &message::result(&mem, &turn))?;
    Ok(())
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut hex = String::new();
    for byte in digest.iter() {
        hex.push_str(&format!("{:02x}", byte));
    }
    hex
}

struct NetworkEnv<'a> {
    stream: &'a mut TcpStream,
    stop: Option<Stop>,
}

impl NetworkEnv<'_> {
    fn ask(&mut self, question: u8, payload: &[u8], expected: u8) -> Option<Vec<u8>> {
        if self.stop.is_some() {
            return None;
        }
        match self.exchange(question, payload, expected) {
            Ok(answer) => Some(answer),
            Err(stop) => {
                self.stop = Some(stop);
                None
            }
        }
    }

    fn exchange(&mut self, question: u8, payload: &[u8], expected: u8) -> Result<Vec<u8>, Stop> {
        write_frame(self.stream, question, payload)?;
        let frame = read_frame(self.stream)?;
        if frame.kind != expected {
            return Err(Stop::Error("unexpected_message", "mauvaise réponse"));
        }
        Ok(frame.payload)
    }

    fn bad_answer(&mut self) {
        self.stop = Some(Stop::Error("bad_frame", "réponse invalide"));
    }
}

impl Env for NetworkEnv<'_> {
    fn sense(&mut self, k: u8) -> Result<i64, Fault> {
        let answer = match self.ask(SENSE, &message::sense(k), SENSED) {
            Some(answer) => answer,
            None => return Err(Fault::BadSensor),
        };
        let sensed: Sensed = match serde_json::from_slice(&answer) {
            Ok(sensed) => sensed,
            Err(_) => {
                self.bad_answer();
                return Err(Fault::BadSensor);
            }
        };
        match (sensed.value, sensed.fault) {
            (Some(value), None) => Ok(value),
            (None, Some(name)) => match message::runtime_fault_from_name(&name) {
                Some(fault) => Err(fault),
                None => {
                    self.bad_answer();
                    Err(Fault::BadSensor)
                }
            },
            _ => {
                self.bad_answer();
                Err(Fault::BadSensor)
            }
        }
    }

    fn act(&mut self, kind: ActKind, arg: i64) -> bool {
        let answer = match self.ask(ACT, &message::act(kind, arg), ACTED) {
            Some(answer) => answer,
            None => return false,
        };
        match serde_json::from_slice::<Acted>(&answer) {
            Ok(acted) => acted.ok,
            Err(_) => {
                self.bad_answer();
                false
            }
        }
    }

    fn rand(&mut self) -> i64 {
        let answer = match self.ask(RAND, &message::rand(), DREW) {
            Some(answer) => answer,
            None => return 0,
        };
        match serde_json::from_slice::<Drew>(&answer) {
            Ok(drew) => drew.value,
            Err(_) => {
                self.bad_answer();
                0
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};
    use std::thread;

    fn connected_pair() -> (TcpStream, TcpStream) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (server, _) = listener.accept().unwrap();
        (server, client)
    }

    fn start_server() -> TcpStream {
        let (mut server, client) = connected_pair();
        thread::spawn(move || handle_connection(&mut server));
        client
    }

    const HALT_PBC: [u8; 13] = [b'P', b'B', b'C', b'1', 1, 0, 0, 0, 0, 0, 0, 1, 0x00];

    fn submit_halt(client: &mut TcpStream) {
        write_frame(client, SUBMIT, &HALT_PBC).unwrap();
    }

    fn send(client: &mut TcpStream, kind: u8, payload: &str) {
        write_frame(client, kind, payload.as_bytes()).unwrap();
    }

    fn receive(client: &mut TcpStream) -> (u8, Value) {
        let frame = read_frame(client).unwrap();
        (frame.kind, serde_json::from_slice(&frame.payload).unwrap())
    }

    fn assert_error(client: &mut TcpStream, code: &str) {
        let (kind, message) = receive(client);
        assert_eq!(kind, ERROR);
        assert_eq!(message["code"], code);
    }

    fn assert_closed(client: &mut TcpStream) {
        assert_eq!(read_frame(client).err(), Some(FrameError::Closed));
    }

    fn open_and_submit(client: &mut TcpStream) {
        send(client, OPEN, r#"{"proto":1,"client":"test"}"#);
        assert_eq!(receive(client).0, READY);
        submit_halt(client);
        assert_eq!(receive(client).0, SESSION);
    }

    fn exec_request(session: &str, mem_len: usize, budget: i64) -> String {
        json!({ "session": session, "mem": vec![0; mem_len], "budget": budget }).to_string()
    }

    #[test]
    fn full_conversation_gives_a_result() {
        let mut client = start_server();
        send(&mut client, OPEN, r#"{"proto":1}"#);
        let (kind, ready) = receive(&mut client);
        assert_eq!(kind, READY);
        assert_eq!(ready["spec_version"], crate::SPEC_VERSION);

        submit_halt(&mut client);
        let (kind, session) = receive(&mut client);
        assert_eq!(kind, SESSION);
        assert_eq!(session["session"], "1");
        assert_eq!(session["pbc_sha256"], sha256_hex(&HALT_PBC));
        assert_eq!(session["code_len"], 1);

        send(&mut client, EXEC, &exec_request("1", 256, 1000));
        let (kind, result) = receive(&mut client);
        assert_eq!(kind, RESULT);
        assert_eq!(result["gas_used"], 0);
        assert_eq!(result["fault"], Value::Null);
    }

    #[test]
    fn first_message_must_be_open() {
        let mut client = start_server();
        send(&mut client, EXEC, &exec_request("1", 256, 1000));
        assert_error(&mut client, "unexpected_message");
        assert_closed(&mut client);
    }

    #[test]
    fn other_protocol_version_is_refused() {
        let mut client = start_server();
        send(&mut client, OPEN, r#"{"proto":2}"#);
        assert_error(&mut client, "bad_proto");
        assert_closed(&mut client);
    }

    #[test]
    fn invalid_json_is_a_bad_frame() {
        let mut client = start_server();
        send(&mut client, OPEN, "{");
        assert_error(&mut client, "bad_frame");
        assert_closed(&mut client);
    }

    #[test]
    fn unknown_session_keeps_the_connection_open() {
        let mut client = start_server();
        open_and_submit(&mut client);
        send(&mut client, EXEC, &exec_request("2", 256, 1000));
        assert_error(&mut client, "no_such_session");
        send(&mut client, EXEC, &exec_request("1", 256, 1000));
        assert_eq!(receive(&mut client).0, RESULT);
    }

    #[test]
    fn malformed_session_is_a_bad_frame() {
        let mut client = start_server();
        open_and_submit(&mut client);
        send(&mut client, EXEC, &exec_request("a b", 256, 1000));
        assert_error(&mut client, "bad_frame");
        assert_closed(&mut client);
    }

    #[test]
    fn memory_must_have_256_values() {
        let mut client = start_server();
        open_and_submit(&mut client);
        send(&mut client, EXEC, &exec_request("1", 255, 1000));
        assert_error(&mut client, "bad_memory");
        assert_closed(&mut client);
    }

    #[test]
    fn budget_must_be_between_1_and_65535() {
        for budget in [0, 65536] {
            let mut client = start_server();
            open_and_submit(&mut client);
            send(&mut client, EXEC, &exec_request("1", 256, budget));
            assert_error(&mut client, "bad_budget");
            assert_closed(&mut client);
        }
    }

    #[test]
    fn seventeenth_session_is_refused_but_the_connection_stays_open() {
        let mut client = start_server();
        open_and_submit(&mut client);
        for _ in 1..SESSIONS_MAX {
            submit_halt(&mut client);
            assert_eq!(receive(&mut client).0, SESSION);
        }
        submit_halt(&mut client);
        assert_error(&mut client, "too_many_sessions");
        send(&mut client, EXEC, &exec_request("16", 256, 1000));
        assert_eq!(receive(&mut client).0, RESULT);
    }

    fn sense_program() -> Program {
        Program {
            constants: Vec::new(),
            code: vec![0x60, 7, 0xF0, 0x00],
        }
    }

    #[test]
    fn sense_asks_the_client() {
        let (mut server, mut client) = connected_pair();
        let client_side = thread::spawn(move || {
            let (kind, question) = receive(&mut client);
            assert_eq!(kind, SENSE);
            assert_eq!(question["k"], 7);
            send(&mut client, SENSED, r#"{"value":5}"#);
        });
        let mut env = NetworkEnv {
            stream: &mut server,
            stop: None,
        };
        let turn = run_turn(&sense_program(), &mut [0; 256], 1000, &mut env);
        client_side.join().unwrap();
        assert_eq!(env.stop, None);
        assert_eq!(turn.fault, None);
        assert_eq!(turn.trace, [5]);
    }

    #[test]
    fn sensed_fault_stops_the_turn() {
        let (mut server, mut client) = connected_pair();
        let client_side = thread::spawn(move || {
            receive(&mut client);
            send(&mut client, SENSED, r#"{"fault":"BadSensor"}"#);
        });
        let mut env = NetworkEnv {
            stream: &mut server,
            stop: None,
        };
        let turn = run_turn(&sense_program(), &mut [0; 256], 1000, &mut env);
        client_side.join().unwrap();
        assert_eq!(env.stop, None);
        assert_eq!(turn.fault, Some(Fault::BadSensor));
    }

    #[test]
    fn wrong_reply_is_an_unexpected_message() {
        let (mut server, mut client) = connected_pair();
        let client_side = thread::spawn(move || {
            receive(&mut client);
            send(&mut client, ACTED, r#"{"ok":true}"#);
        });
        let mut env = NetworkEnv {
            stream: &mut server,
            stop: None,
        };
        run_turn(&sense_program(), &mut [0; 256], 1000, &mut env);
        client_side.join().unwrap();
        assert_eq!(
            env.stop,
            Some(Stop::Error("unexpected_message", "mauvaise réponse"))
        );
    }

    #[test]
    fn client_leaving_during_a_question_stops_silently() {
        let (mut server, mut client) = connected_pair();
        let client_side = thread::spawn(move || {
            receive(&mut client);
        });
        let mut env = NetworkEnv {
            stream: &mut server,
            stop: None,
        };
        run_turn(&sense_program(), &mut [0; 256], 1000, &mut env);
        client_side.join().unwrap();
        assert_eq!(env.stop, Some(Stop::Silent));
    }
}
