//! Record-number arrays. Port of `ODYNARRB.cpp` (`DynArrayB`) as used for game objects.
//!
//! Game objects refer to each other by 1-based record numbers. Deleted slots are reused, and *which* slot a
//! new object gets is visible in the game state (the record number is the object's identity), so slot reuse
//! must match the C++ exactly:
//! - `reuse_interval_days == 0`: last deleted, first reused (LIFO).
//! - otherwise: oldest deleted first (FIFO), and only once `game_date >= deleted_date + reuse_interval_days`.
//!   If the oldest slot is not old enough, the array grows instead.

use std::marker::PhantomData;
use std::num::NonZeroU16;

/// A typed 1-based record number. `Recno<Unit>` cannot be used to index a firm array.
pub struct Recno<T> {
    n: NonZeroU16,
    _t: PhantomData<fn() -> T>,
}

impl<T> Recno<T> {
    pub fn new(n: u16) -> Option<Self> {
        NonZeroU16::new(n).map(|n| Self { n, _t: PhantomData })
    }

    pub fn get(self) -> u16 {
        self.n.get()
    }

    /// From a C++ `short recno` field, where 0 means none.
    pub fn from_short(n: i16) -> Option<Self> {
        u16::try_from(n).ok().and_then(Self::new)
    }
}

// Manual impls: derives would require T: Clone etc.
impl<T> Clone for Recno<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for Recno<T> {}
impl<T> PartialEq for Recno<T> {
    fn eq(&self, o: &Self) -> bool {
        self.n == o.n
    }
}
impl<T> Eq for Recno<T> {}
impl<T> PartialOrd for Recno<T> {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}
impl<T> Ord for Recno<T> {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        self.n.cmp(&o.n)
    }
}
impl<T> std::hash::Hash for Recno<T> {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        self.n.hash(h)
    }
}
impl<T> std::fmt::Debug for Recno<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "#{}", self.n)
    }
}

/// A deleted slot waiting for reuse (`EmptyRoom`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmptyRoom {
    pub recno: u16,
    pub deleted_game_date: i32,
}

/// Port of `DynArrayB` holding game objects. Iteration is in record-number order, skipping deleted slots,
/// which is the order every C++ `for( i=array.size() ; i>0 ; i-- )` / `for( i=1 ; i<=size() ; i++ )` loop sees.
#[derive(Debug, Clone)]
pub struct RecnoArray<T> {
    slots: Vec<Option<T>>,
    empty_rooms: Vec<EmptyRoom>,
    reuse_interval_days: i32,
}

impl<T> Default for RecnoArray<T> {
    fn default() -> Self {
        Self::new(0)
    }
}

impl<T> RecnoArray<T> {
    pub fn new(reuse_interval_days: i32) -> Self {
        Self {
            slots: Vec::new(),
            empty_rooms: Vec::new(),
            reuse_interval_days,
        }
    }

    /// `DynArray::size()`: the highest record number ever used, including deleted slots.
    pub fn size(&self) -> usize {
        self.slots.len()
    }

    /// `DynArrayB::packed_size()`: live objects.
    pub fn packed_size(&self) -> usize {
        self.slots.len() - self.empty_rooms.len()
    }

    pub fn is_deleted(&self, recno: usize) -> bool {
        recno == 0 || self.slots.get(recno - 1).is_none_or(Option::is_none)
    }

    pub fn get(&self, r: Recno<T>) -> Option<&T> {
        self.slots.get(r.get() as usize - 1)?.as_ref()
    }

    pub fn get_mut(&mut self, r: Recno<T>) -> Option<&mut T> {
        self.slots.get_mut(r.get() as usize - 1)?.as_mut()
    }

    /// Access by raw 1-based number, for ported code that carries `short` record numbers.
    pub fn get_n(&self, recno: usize) -> Option<&T> {
        self.slots.get(recno.checked_sub(1)?)?.as_ref()
    }

    pub fn get_n_mut(&mut self, recno: usize) -> Option<&mut T> {
        self.slots.get_mut(recno.checked_sub(1)?)?.as_mut()
    }

    // port of ODYNARRB.cpp: DynArrayB::linkin()
    /// Adds an object and returns its record number, reusing a slot exactly as the C++ does.
    pub fn linkin(&mut self, value: T, game_date: i32) -> Recno<T> {
        let reused = if self.empty_rooms.is_empty() {
            None
        } else if self.reuse_interval_days != 0 {
            let oldest = self.empty_rooms[0];
            if game_date >= oldest.deleted_game_date + self.reuse_interval_days {
                self.empty_rooms.remove(0);
                Some(oldest.recno)
            } else {
                None
            }
        } else {
            self.empty_rooms.pop().map(|r| r.recno)
        };
        let recno = match reused {
            Some(r) => {
                self.slots[r as usize - 1] = Some(value);
                r
            }
            None => {
                self.slots.push(Some(value));
                u16::try_from(self.slots.len()).expect("more than 65535 records")
            }
        };
        Recno::new(recno).expect("record numbers start at 1")
    }

    // port of ODYNARRB.cpp: DynArrayB::linkout()
    /// Deletes an object, remembering its slot and the deletion date. Ignores 0 and numbers past the end,
    /// like the C++. Returns the removed object.
    pub fn linkout(&mut self, recno: usize, game_date: i32) -> Option<T> {
        if recno == 0 || recno > self.slots.len() {
            return None;
        }
        let old = self.slots[recno - 1].take();
        debug_assert!(old.is_some(), "linkout of already deleted record {recno}");
        self.empty_rooms.push(EmptyRoom {
            recno: recno as u16,
            deleted_game_date: game_date,
        });
        old
    }

    /// Live objects in record-number order.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = (Recno<T>, &T)> {
        self.slots
            .iter()
            .enumerate()
            .filter_map(|(i, s)| s.as_ref().map(|v| (Recno::new(i as u16 + 1).expect("nonzero"), v)))
    }

    /// The reuse queue, for saving and for state comparison.
    pub fn empty_rooms(&self) -> &[EmptyRoom] {
        &self.empty_rooms
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lifo_reuse_without_interval() {
        let mut a = RecnoArray::new(0);
        for v in 1..=4 {
            a.linkin(v, 0);
        }
        a.linkout(2, 0);
        a.linkout(3, 0);
        assert_eq!(a.packed_size(), 2);
        assert_eq!(a.linkin(10, 0).get(), 3, "last deleted first");
        assert_eq!(a.linkin(11, 0).get(), 2);
        assert_eq!(a.linkin(12, 0).get(), 5, "then grow");
        assert_eq!(a.size(), 5);
    }

    #[test]
    fn fifo_reuse_waits_for_interval() {
        let mut a = RecnoArray::new(30);
        for v in 1..=3 {
            a.linkin(v, 100);
        }
        a.linkout(1, 100);
        a.linkout(3, 110);
        assert_eq!(a.linkin(4, 129).get(), 4, "oldest room is only 29 days old: grow");
        assert_eq!(a.linkin(5, 130).get(), 1, "oldest room reused after 30 days");
        assert_eq!(a.linkin(6, 130).get(), 5, "next room (deleted day 110) not ready");
        assert_eq!(a.linkin(7, 140).get(), 3);
    }

    #[test]
    fn linkout_ignores_out_of_range() {
        let mut a: RecnoArray<i32> = RecnoArray::new(0);
        a.linkin(1, 0);
        assert!(a.linkout(0, 0).is_none());
        assert!(a.linkout(5, 0).is_none());
        assert_eq!(a.empty_rooms().len(), 0);
        assert!(a.is_deleted(0) && !a.is_deleted(1) && a.is_deleted(2));
    }

    #[test]
    fn iterates_in_recno_order_skipping_deleted() {
        let mut a = RecnoArray::new(0);
        for v in ["a", "b", "c"] {
            a.linkin(v, 0);
        }
        a.linkout(2, 0);
        let v: Vec<_> = a.iter().map(|(r, v)| (r.get(), *v)).collect();
        assert_eq!(v, vec![(1, "a"), (3, "c")]);
    }
}
