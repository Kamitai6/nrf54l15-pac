#[doc = "Register `TASKS_PLLEN` writer"]
pub type W = crate::W<TasksPllenSpec>;
#[doc = "Enable RADIO in PLL mode (standby for either TX or RX)\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TasksPllen {
    #[doc = "1: Trigger task"]
    Trigger = 1,
}
impl From<TasksPllen> for bool {
    #[inline(always)]
    fn from(variant: TasksPllen) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TASKS_PLLEN` writer - Enable RADIO in PLL mode (standby for either TX or RX)"]
pub type TasksPllenW<'a, REG> = crate::BitWriter<'a, REG, TasksPllen>;
impl<'a, REG> TasksPllenW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Trigger task"]
    #[inline(always)]
    pub fn trigger(self) -> &'a mut crate::W<REG> {
        self.variant(TasksPllen::Trigger)
    }
}
impl W {
    #[doc = "Bit 0 - Enable RADIO in PLL mode (standby for either TX or RX)"]
    #[inline(always)]
    pub fn tasks_pllen(&mut self) -> TasksPllenW<'_, TasksPllenSpec> {
        TasksPllenW::new(self, 0)
    }
}
#[doc = "Enable RADIO in PLL mode (standby for either TX or RX)\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tasks_pllen::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TasksPllenSpec;
impl crate::RegisterSpec for TasksPllenSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`tasks_pllen::W`](W) writer structure"]
impl crate::Writable for TasksPllenSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TASKS_PLLEN to value 0"]
impl crate::Resettable for TasksPllenSpec {}
