#!/usr/bin/env python3
import inspect
import coriolis.Hurricane as Hurricane

# Get all public classes
classes = {}
for name in dir(Hurricane):
    if name.startswith('_'):
        continue
    obj = getattr(Hurricane, name)
    if inspect.isclass(obj):
        # Get public methods (non-underscore)
        methods = []
        for method_name in dir(obj):
            if not method_name.startswith('_'):
                methods.append(method_name)
        classes[name] = methods

# Already ported classes
ported = {'Box', 'Interval', 'Point', 'Transformation', 'DbU', 'DataBase', 'Library', 'Cell'}

# Print results
print("=== PUBLIC CLASSES AND METHODS ===")
for class_name in sorted(classes.keys()):
    methods = classes[class_name]
    status = "✓ PORTED" if class_name in ported else "NOT PORTED"
    print(f"{class_name}: {len(methods)} methods [{status}]")
    # print(f"  Methods: {', '.join(sorted(methods))}")

print("\n=== SUMMARY ===")
not_ported = [c for c in sorted(classes.keys()) if c not in ported]
print(f"Total classes: {len(classes)}")
print(f"Ported: {len([c for c in classes if c in ported])}")
print(f"Not ported ({len(not_ported)}): {', '.join(not_ported)}")
