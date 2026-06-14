#[doc = "Register `CFO_STAT` reader"]
pub type R = crate::R<CfoStatSpec>;
#[doc = "SYNC ok\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Syncok {
    #[doc = "0: Unspecified"]
    SyncNotOk = 0,
    #[doc = "1: Unspecified"]
    SyncOk = 1,
}
impl From<Syncok> for bool {
    #[inline(always)]
    fn from(variant: Syncok) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `SYNCOK` reader - SYNC ok"]
pub type SyncokR = crate::BitReader<Syncok>;
impl SyncokR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Syncok {
        match self.bits {
            false => Syncok::SyncNotOk,
            true => Syncok::SyncOk,
        }
    }
    #[doc = "Unspecified"]
    #[inline(always)]
    pub fn is_sync_not_ok(&self) -> bool {
        *self == Syncok::SyncNotOk
    }
    #[doc = "Unspecified"]
    #[inline(always)]
    pub fn is_sync_ok(&self) -> bool {
        *self == Syncok::SyncOk
    }
}
impl R {
    #[doc = "Bit 12 - SYNC ok"]
    #[inline(always)]
    pub fn syncok(&self) -> SyncokR {
        SyncokR::new(((self.bits >> 12) & 1) != 0)
    }
}
#[doc = "Carrier freq. offset estimate\n\nYou can [`read`](crate::Reg::read) this register and get [`cfo_stat::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CfoStatSpec;
impl crate::RegisterSpec for CfoStatSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cfo_stat::R`](R) reader structure"]
impl crate::Readable for CfoStatSpec {}
#[doc = "`reset()` method sets CFO_STAT to value 0"]
impl crate::Resettable for CfoStatSpec {}
