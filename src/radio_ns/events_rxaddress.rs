#[doc = "Register `EVENTS_RXADDRESS` reader"]
pub type R = crate::R<EventsRxaddressSpec>;
#[doc = "Register `EVENTS_RXADDRESS` writer"]
pub type W = crate::W<EventsRxaddressSpec>;
#[doc = "Address received\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventsRxaddress {
    #[doc = "0: Event not generated"]
    NotGenerated = 0,
    #[doc = "1: Event generated"]
    Generated = 1,
}
impl From<EventsRxaddress> for bool {
    #[inline(always)]
    fn from(variant: EventsRxaddress) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `EVENTS_RXADDRESS` reader - Address received"]
pub type EventsRxaddressR = crate::BitReader<EventsRxaddress>;
impl EventsRxaddressR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> EventsRxaddress {
        match self.bits {
            false => EventsRxaddress::NotGenerated,
            true => EventsRxaddress::Generated,
        }
    }
    #[doc = "Event not generated"]
    #[inline(always)]
    pub fn is_not_generated(&self) -> bool {
        *self == EventsRxaddress::NotGenerated
    }
    #[doc = "Event generated"]
    #[inline(always)]
    pub fn is_generated(&self) -> bool {
        *self == EventsRxaddress::Generated
    }
}
#[doc = "Field `EVENTS_RXADDRESS` writer - Address received"]
pub type EventsRxaddressW<'a, REG> = crate::BitWriter<'a, REG, EventsRxaddress>;
impl<'a, REG> EventsRxaddressW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Event not generated"]
    #[inline(always)]
    pub fn not_generated(self) -> &'a mut crate::W<REG> {
        self.variant(EventsRxaddress::NotGenerated)
    }
    #[doc = "Event generated"]
    #[inline(always)]
    pub fn generated(self) -> &'a mut crate::W<REG> {
        self.variant(EventsRxaddress::Generated)
    }
}
impl R {
    #[doc = "Bit 0 - Address received"]
    #[inline(always)]
    pub fn events_rxaddress(&self) -> EventsRxaddressR {
        EventsRxaddressR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Address received"]
    #[inline(always)]
    pub fn events_rxaddress(&mut self) -> EventsRxaddressW<'_, EventsRxaddressSpec> {
        EventsRxaddressW::new(self, 0)
    }
}
#[doc = "Address received\n\nYou can [`read`](crate::Reg::read) this register and get [`events_rxaddress::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`events_rxaddress::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct EventsRxaddressSpec;
impl crate::RegisterSpec for EventsRxaddressSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`events_rxaddress::R`](R) reader structure"]
impl crate::Readable for EventsRxaddressSpec {}
#[doc = "`write(|w| ..)` method takes [`events_rxaddress::W`](W) writer structure"]
impl crate::Writable for EventsRxaddressSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets EVENTS_RXADDRESS to value 0"]
impl crate::Resettable for EventsRxaddressSpec {}
