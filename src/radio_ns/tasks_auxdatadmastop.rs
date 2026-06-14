#[doc = "Register `TASKS_AUXDATADMASTOP` writer"]
pub type W = crate::W<TasksAuxdatadmastopSpec>;
#[doc = "Stop ongoing DMA transaction of acquisition\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TasksAuxdatadmastop {
    #[doc = "1: Trigger task"]
    Trigger = 1,
}
impl From<TasksAuxdatadmastop> for bool {
    #[inline(always)]
    fn from(variant: TasksAuxdatadmastop) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TASKS_AUXDATADMASTOP` writer - Stop ongoing DMA transaction of acquisition"]
pub type TasksAuxdatadmastopW<'a, REG> = crate::BitWriter<'a, REG, TasksAuxdatadmastop>;
impl<'a, REG> TasksAuxdatadmastopW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Trigger task"]
    #[inline(always)]
    pub fn trigger(self) -> &'a mut crate::W<REG> {
        self.variant(TasksAuxdatadmastop::Trigger)
    }
}
impl W {
    #[doc = "Bit 0 - Stop ongoing DMA transaction of acquisition"]
    #[inline(always)]
    pub fn tasks_auxdatadmastop(&mut self) -> TasksAuxdatadmastopW<'_, TasksAuxdatadmastopSpec> {
        TasksAuxdatadmastopW::new(self, 0)
    }
}
#[doc = "Stop ongoing DMA transaction of acquisition\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tasks_auxdatadmastop::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TasksAuxdatadmastopSpec;
impl crate::RegisterSpec for TasksAuxdatadmastopSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`tasks_auxdatadmastop::W`](W) writer structure"]
impl crate::Writable for TasksAuxdatadmastopSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TASKS_AUXDATADMASTOP to value 0"]
impl crate::Resettable for TasksAuxdatadmastopSpec {}
