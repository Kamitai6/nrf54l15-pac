#[doc = "Register `EVENTS_CSTONESEND` reader"]
pub type R = crate::R<EventsCstonesendSpec>;
#[doc = "Register `EVENTS_CSTONESEND` writer"]
pub type W = crate::W<EventsCstonesendSpec>;
#[doc = "The channel sounding tone processing is complete\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventsCstonesend {
    #[doc = "0: Event not generated"]
    NotGenerated = 0,
    #[doc = "1: Event generated"]
    Generated = 1,
}
impl From<EventsCstonesend> for bool {
    #[inline(always)]
    fn from(variant: EventsCstonesend) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EVENTS_CSTONESEND` reader - The channel sounding tone processing is complete"]
pub type EventsCstonesendR = crate::BitReader<EventsCstonesend>;
impl EventsCstonesendR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> EventsCstonesend {
        match self.bits {
            false => EventsCstonesend::NotGenerated,
            true => EventsCstonesend::Generated,
        }
    }
    #[doc = "Event not generated"]
    #[inline(always)]
    pub fn is_not_generated(&self) -> bool {
        *self == EventsCstonesend::NotGenerated
    }
    #[doc = "Event generated"]
    #[inline(always)]
    pub fn is_generated(&self) -> bool {
        *self == EventsCstonesend::Generated
    }
}
#[doc = "Field `EVENTS_CSTONESEND` writer - The channel sounding tone processing is complete"]
pub type EventsCstonesendW<'a, REG> = crate::BitWriter<'a, REG, EventsCstonesend>;
impl<'a, REG> EventsCstonesendW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Event not generated"]
    #[inline(always)]
    pub fn not_generated(self) -> &'a mut crate::W<REG> {
        self.variant(EventsCstonesend::NotGenerated)
    }
    #[doc = "Event generated"]
    #[inline(always)]
    pub fn generated(self) -> &'a mut crate::W<REG> {
        self.variant(EventsCstonesend::Generated)
    }
}
impl R {
    #[doc = "Bit 0 - The channel sounding tone processing is complete"]
    #[inline(always)]
    pub fn events_cstonesend(&self) -> EventsCstonesendR {
        EventsCstonesendR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - The channel sounding tone processing is complete"]
    #[inline(always)]
    pub fn events_cstonesend(&mut self) -> EventsCstonesendW<'_, EventsCstonesendSpec> {
        EventsCstonesendW::new(self, 0)
    }
}
#[doc = "The channel sounding tone processing is complete\n\nYou can [`read`](crate::Reg::read) this register and get [`events_cstonesend::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`events_cstonesend::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct EventsCstonesendSpec;
impl crate::RegisterSpec for EventsCstonesendSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`events_cstonesend::R`](R) reader structure"]
impl crate::Readable for EventsCstonesendSpec {}
#[doc = "`write(|w| ..)` method takes [`events_cstonesend::W`](W) writer structure"]
impl crate::Writable for EventsCstonesendSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets EVENTS_CSTONESEND to value 0"]
impl crate::Resettable for EventsCstonesendSpec {}
