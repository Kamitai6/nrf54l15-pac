#[doc = "Register `TASKS_CSTONESSTART` writer"]
pub type W = crate::W<TasksCstonesstartSpec>;
#[doc = "Start tone processing for channel sounding\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TasksCstonesstart {
    #[doc = "1: Trigger task"]
    Trigger = 1,
}
impl From<TasksCstonesstart> for bool {
    #[inline(always)]
    fn from(variant: TasksCstonesstart) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TASKS_CSTONESSTART` writer - Start tone processing for channel sounding"]
pub type TasksCstonesstartW<'a, REG> = crate::BitWriter<'a, REG, TasksCstonesstart>;
impl<'a, REG> TasksCstonesstartW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Trigger task"]
    #[inline(always)]
    pub fn trigger(self) -> &'a mut crate::W<REG> {
        self.variant(TasksCstonesstart::Trigger)
    }
}
impl W {
    #[doc = "Bit 0 - Start tone processing for channel sounding"]
    #[inline(always)]
    pub fn tasks_cstonesstart(&mut self) -> TasksCstonesstartW<'_, TasksCstonesstartSpec> {
        TasksCstonesstartW::new(self, 0)
    }
}
#[doc = "Start tone processing for channel sounding\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`tasks_cstonesstart::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TasksCstonesstartSpec;
impl crate::RegisterSpec for TasksCstonesstartSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`tasks_cstonesstart::W`](W) writer structure"]
impl crate::Writable for TasksCstonesstartSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets TASKS_CSTONESSTART to value 0"]
impl crate::Resettable for TasksCstonesstartSpec {}
