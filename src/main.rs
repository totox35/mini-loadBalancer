use std::net::{TcpListener, TcpStream, SocketAddr};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use std::fs;
use serde::Deserialize;

#[derive(Deserialize, Clone)]
struct Config {
    bind_address: String,
    backends: Vec<u16>,
}

fn handle_client(client_stream: TcpStream, target_port: u16){
    let target_adress = format!("127.0.0.1:{}", target_port);

    match TcpStream::connect(target_adress){
        Ok(backend_stream) => {

            let mut client_reader = client_stream.try_clone().unwrap();
            let mut client_writer = client_stream;

            let mut backend_reader = backend_stream.try_clone().unwrap();
            let mut backend_writer = backend_stream;

            thread::spawn(move || {
                std::io::copy(&mut client_reader, &mut backend_writer).ok();
            });

            std::io::copy(&mut backend_reader, &mut client_writer).ok();
        }
        Err(e) => {
            println!("Erreur : {}", e)
        }
    }
}

fn start_health_check(all_backend: Vec<u16>, active_backends: Arc<Mutex<Vec<u16>>>){
    thread::spawn(move || {
        loop{
            let mut up_servers = Vec::new();

            for &port in &all_backend{
                let addr_str = format!("127.0.0.1:{}", port);
                let addr: SocketAddr = addr_str.parse().unwrap();

                if TcpStream::connect_timeout(&addr,Duration::from_secs(2)).is_ok(){
                    up_servers.push(port);
                }
            }
            {
                let mut active = active_backends.lock().unwrap();
                *active = up_servers.clone();
            }
            println!("[HEALTH CHECK] Serveurs en ligne : {:?}", up_servers);
            thread::sleep(Duration::from_secs(10));
        }
    });
}

fn run_load_balancer(){
    let config_data = fs::read_to_string("config.json").expect("Impossible de lire la configuration");
    let config: Config = serde_json::from_str(&config_data).expect("Erreur de format de configuration");
    
    let listener = TcpListener::bind(&config.bind_address).unwrap();
    println!("Load Balancer écoute sur {}...", config.bind_address);

    let active_backends = Arc::new(Mutex::new(config.backends.clone()));

    start_health_check(config.backends.clone(), Arc::clone(&active_backends));

    for stream in listener.incoming(){
        match stream {
            Ok(client_stream) => {

                let en_vie = active_backends.lock().unwrap().clone();

                if en_vie.is_empty() {
                    println!("Désolé, aucun serveur  n'est disponible !");
                    continue;
                }

                let client_ip = client_stream.peer_addr().unwrap().ip();
                let ip_sum: usize = client_ip.to_string().chars().map(|c| c as usize).sum();
                
                let index: usize = ip_sum % en_vie.len();
                let target_port = en_vie[index];

                println!("Client IP: {} -> Redirection fixe vers {}", client_ip, target_port);

                thread::spawn(move || {
                    handle_client(client_stream, target_port);
                });
            }
            Err(e) => {
                println!("erreur : {}",e)
            }
        }
    }
}

fn main(){
    run_load_balancer();
}