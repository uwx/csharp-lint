// rules: CS8609 CS8610 CS8613 CS8614 CS8616 CS8617
#nullable enable
using System.Collections.Generic;
namespace c8;
public static class Prog { public static void Main() { } }
public abstract class Ba { public abstract void A(List<string?> a); public abstract void Ok(IEnumerable<string> a); public abstract List<string?> W { set; } }
public class De : Ba { public override void A(List<string> a) { } public override void Ok(IEnumerable<string?> a) { } public override List<string> W { set { } } } //~ CS8610
public interface II { void A(List<string?> a); void B(string?[] a, int n); }
public class Im : II { public void A(List<string> a) { } public void B(string[] a, int n) { } } //~ CS8614
public class Ie : II { void II.A(List<string> a) { } void II.B(string[] a, int n) { } } //~ CS8617
public class Ge<T> { public virtual void M(List<T> t) { } } public class Gs : Ge<string?> { public override void M(List<string> t) { } } public class Go : Ge<string> { public override void M(List<string> t) { } } //~ CS8610
