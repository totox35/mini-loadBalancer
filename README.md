# Mini TCP Load Balancer

This is a simple TCP load balancer built in Rust.

It distributes incoming network traffic across multiple backend servers.
The project supports dynamic routing strategies configured via a JSON file.

Supported:
- Round-Robin
- Random
- IP Hashing

It also features a basic health check system to detect inactive backends.