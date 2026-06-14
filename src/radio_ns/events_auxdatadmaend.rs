#[doc = "Register `EVENTS_AUXDATADMAEND` reader"]
pub type R = crate::R<EventsAuxdatadmaendSpec>;
#[doc = "Register `EVENTS_AUXDATADMAEND` writer"]
pub type W = crate::W<EventsAuxdatadmaendSpec>;
#[doc = "AUXDATA DMA end\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventsAuxdatadmaend {
    #[doc = "0: Event not generated"]
    NotGenerated = 0,
    #[doc = "1: Event generated"]
    Generated = 1,
}
impl From<EventsAuxdatadmaend> for bool {
    #[inline(always)]
    fn from(variant: EventsAuxdatadmaend) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EVENTS_AUXDATADMAEND` reader - AUXDATA DMA end"]
pub type EventsAuxdatadmaendR = crate::BitReader<EventsAuxdatadmaend>;
impl EventsAuxdatadmaendR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> EventsAuxdatadmaend {
        match self.bits {
            false => EventsAuxdatadmaend::NotGenerated,
            true => EventsAuxdatadmaend::Generated,
        }
    }
    #[doc = "Event not generated"]
    #[inline(always)]
    pub fn is_not_generated(&self) -> bool {
        *self == EventsAuxdatadmaend::NotGenerated
    }
    #[doc = "Event generated"]
    #[inline(always)]
    pub fn is_generated(&self) -> bool {
        *self == EventsAuxdatadmaend::Generated
    }
}
#[doc = "Field `EVENTS_AUXDATADMAEND` writer - AUXDATA DMA end"]
pub type EventsAuxdatadmaendW<'a, REG> = crate::BitWriter<'a, REG, EventsAuxdatadmaend>;
impl<'a, REG> EventsAuxdatadmaendW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Event not generated"]
    #[inline(always)]
    pub fn not_generated(self) -> &'a mut crate::W<REG> {
        self.variant(EventsAuxdatadmaend::NotGenerated)
    }
    #[doc = "Event generated"]
    #[inline(always)]
    pub fn generated(self) -> &'a mut crate::W<REG> {
        self.variant(EventsAuxdatadmaend::Generated)
    }
}
impl R {
    #[doc = "Bit 0 - AUXDATA DMA end"]
    #[inline(always)]
    pub fn events_auxdatadmaend(&self) -> EventsAuxdatadmaendR {
        EventsAuxdatadmaendR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - AUXDATA DMA end"]
    #[inline(always)]
    pub fn events_auxdatadmaend(&mut self) -> EventsAuxdatadmaendW<'_, EventsAuxdatadmaendSpec> {
        EventsAuxdatadmaendW::new(self, 0)
    }
}
#[doc = "AUXDATA DMA end\n\nYou can [`read`](crate::Reg::read) this register and get [`events_auxdatadmaend::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`events_auxdatadmaend::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct EventsAuxdatadmaendSpec;
impl crate::RegisterSpec for EventsAuxdatadmaendSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`events_auxdatadmaend::R`](R) reader structure"]
impl crate::Readable for EventsAuxdatadmaendSpec {}
#[doc = "`write(|w| ..)` method takes [`events_auxdatadmaend::W`](W) writer structure"]
impl crate::Writable for EventsAuxdatadmaendSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets EVENTS_AUXDATADMAEND to value 0"]
impl crate::Resettable for EventsAuxdatadmaendSpec {}
