// rules: PossibleInterfaceMemberAmbiguity
namespace More82;

public interface IAmbigA { void M(); }
public interface IAmbigB { void M(); }
public interface IAmbigC : IAmbigA, IAmbigB { } //~ PossibleInterfaceMemberAmbiguity
