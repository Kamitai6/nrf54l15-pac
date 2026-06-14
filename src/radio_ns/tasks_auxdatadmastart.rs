#[doc = "Register `TASKS_AUXDATADMASTART` writer"]
pub type W = crate::W<TasksAuxdatadmastartSpec>;
#[doc = "Start DMA transaction of acquisition\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TasksAuxdatadmastart {
    #[doc = "1: Trigger task"]
    Trigger = 1,
}
impl From<TasksAuxdatadmastart> for bool {
    #[inline(always)]
    fn from(variant: TasksAuxdatadmastart) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TASKS_AUXDATADMASTART` writer - Start DMA transaction of acquisition"]
pub type TasksAuxdatadmastartW<'a, REG> = crate::BitWriter<'a, REG, TasksAuxdatadmastart>;
impl<'a, REG> TasksAuxdatadmastartW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Trigger task"]
    #[inline(always)]
    pub fn trigger(self) -> &'a mut crate::W<REG> {
        self.variant(TasksAuxdatadmastart::Trigger)
    }
}
impl W {
    #[doc = "Bit 0 - Start DMA transaction of acquisition"]
    #[inline(always)]
    pub fn tasks_auxdatadmastart(&mut self) -> TasksAuxdatadmastartW<'_, TasksAuxdatadmastartSpec> {
        TasksAuxdatadmastartW::new(self, 0)
    }
}
#[doc = "Start DMA transaction of acquisition\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tasks_auxdatadmastart::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TasksAuxdatadmastartSpec;
impl crate::RegisterSpec for TasksAuxdatadmastartSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`tasks_auxdatadmastart::W`](W) writer structure"]
impl crate::Writable for TasksAuxdatadmastartSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TASKS_AUXDATADMASTART to value 0"]
impl crate::Resettable for TasksAuxdatadmastartSpec {}
