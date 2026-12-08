use async_trait::async_trait;
use std::net::IpAddr;

#[derive(Clone, Debug)]
pub struct FlowInfo {
    ip: IpAddr,
}

// ANCHOR: slide
#[async_trait]
pub trait Flows: Send + Sync {
    async fn get(&self, flow_ip: &IpAddr) -> Option<FlowInfo>;
    async fn all(&self) -> Vec<FlowInfo>;
}
// ANCHOR_END: slide

struct KnownFlows(Vec<FlowInfo>);

#[async_trait]
impl Flows for KnownFlows {
    async fn get(&self, flow_ip: &IpAddr) -> Option<FlowInfo> {
        self.0.iter().find(|flow| flow.ip == *flow_ip).cloned()
    }
    async fn all(&self) -> Vec<FlowInfo> {
        self.0.clone()
    }
}

fn main() {
    let ip = IpAddr::from([239, 1, 0, 1]);
    let flows: Box<dyn Flows> = Box::new(KnownFlows(vec![FlowInfo { ip }]));
    println!("{:?}", futures::executor::block_on(flows.get(&ip)));
    println!("{:?}", futures::executor::block_on(flows.all()));
}
