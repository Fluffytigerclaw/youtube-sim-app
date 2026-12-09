pub const TOPICS: [&str; 12] = ["Minecraft","Cooking","Pranks","Tech Review","Road Trip","Challenge","Dog","Roblox","Speedrun","Study With Me","Unboxing","Day In My Life"];
/// [audience, ad rate, search, subscribe rate]
pub const TOP: [[f64; 4]; 12] = [[1.4,0.7,0.8,1.],[1.,1.2,1.4,1.1],[1.3,0.6,0.2,0.9],[0.9,2.,1.6,1.],[0.8,1.,0.5,1.2],[1.5,0.8,0.3,0.9],[1.2,0.9,0.6,1.3],[1.4,0.6,0.9,0.9],[0.7,0.8,0.7,1.3],[0.8,1.1,1.2,0.8],[1.,1.5,1.2,0.8],[0.9,0.9,0.4,1.1]];
/// name, length (min), base quality bonus
pub const FORMATS: [(&str, f64, f64); 8] = [("Short",1.,10.),("Vlog",8.,25.),("Tutorial",12.,35.),("Gaming",20.,50.),("Podcast",30.,60.),("Documentary",20.,40.),("Review",10.,25.),("Compilation",12.,20.)];
pub const FMX: [[f64; 4]; 8] = [[1.;4],[1.,1.1,0.8,1.15],[0.9,1.2,1.7,1.1],[1.25,0.9,1.,0.9],[0.7,1.3,0.8,1.2],[0.9,1.5,1.4,1.1],[1.,1.4,1.2,1.],[1.1,0.8,0.6,0.9]];
pub const UPGRADES: [(&str, f64); 6] = [("Microphone",40.),("Camera",120.),("Editing PC",300.),("Thumbnail Course",200.),("Studio Lights",500.),("Pro Editor",1500.)];
pub const MILESTONES: [(u64, &str); 7] = [(100,"Creator Award"),(500,"Monetization unlocked!"),(10_000,"Silver Play Button"),(100_000,"Gold Play Button"),(1_000_000,"Diamond Play Button"),(10_000_000,"Custom Play Button"),(100_000_000,"Red Diamond Play Button")];
pub const NTH: usize = 24;
pub fn thumb_bonus(i: usize) -> f64 {
    const P: [f64; 12] = [1.2,1.1,0.7,0.9,1.1,0.7,0.5,-0.1,1.,0.8,0.8,0.3];
    P[i % 12] + if i % NTH >= 12 { 0.1 } else { 0.0 }
}
// Growth constants (JS `K`)
pub const K_EB: f64 = 7.; pub const K_EBS: f64 = 250.; pub const K_SB: f64 = 3.; pub const K_CC: f64 = 0.5; pub const K_CS: f64 = 0.35; pub const K_IE: f64 = 0.8;
pub const K_CV: [f64; 2] = [0.012,0.014]; pub const K_SE: [f64; 2] = [0.08,0.1]; pub const K_I0: [f64; 2] = [110.,5.]; pub const K_S0: [f64; 2] = [120.,1.2];
