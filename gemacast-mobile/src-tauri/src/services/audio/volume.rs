use crate::traits::SessionManager;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VolumeMix { pub user_gain: f32, pub match_pc: bool, pub pc_level: Option<f32>, pub pc_muted: bool }
impl Default for VolumeMix {
    fn default() -> Self { Self { user_gain: 1.0, match_pc: false, pc_level: None, pc_muted: false } }
}
impl VolumeMix {
    pub fn effective(&self) -> f32 {
        if !self.match_pc { return self.user_gain; }
        if self.pc_muted { return 0.0; }
        match self.pc_level { Some(level) => self.user_gain * level.clamp(0.0,1.0), None => self.user_gain }
    }
}
pub struct VolumeController;
impl VolumeController {
    pub async fn apply_pc_state(volume_mix: &std::sync::Mutex<VolumeMix>, session: &dyn SessionManager, level: f32, muted: bool) {
        let effective = {
            let mut mix=volume_mix.lock().unwrap();
            mix.pc_level=Some(level); mix.pc_muted=muted;
            mix.match_pc.then(|| mix.effective())
        };
        if let Some(effective)=effective { session.set_volume(effective).await; }
    }
    pub async fn apply_pc_level(volume_mix: &std::sync::Mutex<VolumeMix>, session: &dyn SessionManager, level: f32) {
        Self::apply_pc_state(volume_mix,session,level,false).await;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn default_is_unity_unmatched_unmuted() {
        let m=VolumeMix::default(); assert_eq!(m.user_gain,1.0); assert!(!m.match_pc); assert_eq!(m.pc_level,None); assert!(!m.pc_muted); assert_eq!(m.effective(),1.0);
    }
    #[test] fn matching_off_ignores_pc_level_and_mute() {
        let m=VolumeMix{user_gain:2.0,match_pc:false,pc_level:Some(0.25),pc_muted:true}; assert_eq!(m.effective(),2.0);
    }
    #[test] fn matching_scales_user_gain_by_pc_level() {
        let m=VolumeMix{user_gain:2.0,match_pc:true,pc_level:Some(0.25),pc_muted:false}; assert_eq!(m.effective(),0.5);
    }
    #[test] fn mute_silences_without_erasing_pc_level() {
        let m=VolumeMix{user_gain:4.0,match_pc:true,pc_level:Some(0.7),pc_muted:true}; assert_eq!(m.effective(),0.0); assert_eq!(m.pc_level,Some(0.7));
    }
    #[test] fn zero_level_and_system_mute_are_distinct() {
        let z=VolumeMix{user_gain:0.8,match_pc:true,pc_level:Some(0.0),pc_muted:false};
        let m=VolumeMix{pc_level:Some(0.7),pc_muted:true,..z};
        assert_eq!(z.effective(),0.0); assert_eq!(m.effective(),0.0); assert!(!z.pc_muted); assert!(m.pc_muted);
    }
    #[test] fn unknown_pc_level_keeps_user_gain() {
        let m=VolumeMix{user_gain:0.5,match_pc:true,pc_level:None,pc_muted:false}; assert_eq!(m.effective(),0.5);
    }
    #[test] fn pc_level_is_clamped() {
        let hi=VolumeMix{user_gain:1.0,match_pc:true,pc_level:Some(1.5),pc_muted:false};
        let lo=VolumeMix{user_gain:1.0,match_pc:true,pc_level:Some(-0.2),pc_muted:false};
        assert_eq!(hi.effective(),1.0); assert_eq!(lo.effective(),0.0);
    }
    #[test] fn matching_off_restores_user_gain_when_pc_is_muted() {
        let mut m=VolumeMix{user_gain:1.0,match_pc:true,pc_level:Some(0.1),pc_muted:true};
        assert_eq!(m.effective(),0.0); m.match_pc=false; assert_eq!(m.effective(),1.0);
    }
}
