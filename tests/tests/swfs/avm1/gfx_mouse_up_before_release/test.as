// A dropdown as Dragon Age: Origins' interface makes one (SharedLibrary.Picker): the list's own onMouseUp hides it,
// and the entry acts on its release. Scaleform GFx picks the entry before either runs and queues the clip events
// first, so the entry's onRelease still comes, after the onMouseUp (DAOParagonEngine #497).
var list = _root.createEmptyMovieClip("list", 1);
var entry = list.createEmptyMovieClip("entry", 1);
entry.beginFill(0xFF0000);
entry.moveTo(0, 0);
entry.lineTo(100, 0);
entry.lineTo(100, 100);
entry.lineTo(0, 100);
entry.lineTo(0, 0);
entry.endFill();
entry._x = 50;
entry._y = 50;
entry.onPress = function() {
	trace("entry onPress");
};
entry.onRelease = function() {
	trace("entry onRelease");
};
entry.onReleaseOutside = function() {
	trace("entry onReleaseOutside");
};
entry.onRollOver = function() {
	trace("entry onRollOver");
};
entry.onRollOut = function() {
	trace("entry onRollOut");
};
list.onMouseDown = function() {
	trace("list onMouseDown");
};
list.onMouseUp = function() {
	trace("list onMouseUp: the list hidden");
	this._visible = false;
};
