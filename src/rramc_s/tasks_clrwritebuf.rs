#[doc = "Register `TASKS_CLRWRITEBUF` writer"]
pub type W = crate::W<TasksClrwritebufSpec>;
#[doc = "Clear internal write-buffer\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TasksClrwritebuf {
    #[doc = "1: Trigger task"]
    Trigger = 1,
}
impl From<TasksClrwritebuf> for bool {
    #[inline(always)]
    fn from(variant: TasksClrwritebuf) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TASKS_CLRWRITEBUF` writer - Clear internal write-buffer"]
pub type TasksClrwritebufW<'a, REG> = crate::BitWriter<'a, REG, TasksClrwritebuf>;
impl<'a, REG> TasksClrwritebufW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Trigger task"]
    #[inline(always)]
    pub fn trigger(self) -> &'a mut crate::W<REG> {
        self.variant(TasksClrwritebuf::Trigger)
    }
}
impl W {
    #[doc = "Bit 0 - Clear internal write-buffer"]
    #[inline(always)]
    pub fn tasks_clrwritebuf(&mut self) -> TasksClrwritebufW<'_, TasksClrwritebufSpec> {
        TasksClrwritebufW::new(self, 0)
    }
}
#[doc = "Clear internal write-buffer\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tasks_clrwritebuf::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TasksClrwritebufSpec;
impl crate::RegisterSpec for TasksClrwritebufSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`tasks_clrwritebuf::W`](W) writer structure"]
impl crate::Writable for TasksClrwritebufSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TASKS_CLRWRITEBUF to value 0"]
impl crate::Resettable for TasksClrwritebufSpec {}
